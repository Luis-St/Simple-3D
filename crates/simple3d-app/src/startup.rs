//! Completing the launch that started the process (startup notification).
//!
//! Launched from the dock or the app grid, the desktop passes a token in `XDG_ACTIVATION_TOKEN`
//! (Wayland) or `DESKTOP_STARTUP_ID` (X11) and shows a busy cursor until the new window hands it
//! back. eframe builds the window without it, and winit only uses a token given at creation, so the
//! launch used to be left to time out: 5 to 10 seconds of busy cursor, no dock item and no focus.
//! Here the token is taken from the environment before anything starts and handed back as soon as
//! the root window exists, which is when winit itself would have used it.

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

/// The variables a launcher passes the token in, Wayland's first.
const VARS: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

/// The token this process was launched with.
pub struct Token(String);

/// Takes the launch token out of the environment, so nothing spawned later inherits it and claims
/// this launch. Call before any thread starts.
pub fn take() -> Option<Token> {
    let token = VARS.iter().find_map(|var| std::env::var(var).ok()).filter(|t| !t.is_empty());
    for var in VARS {
        std::env::remove_var(var);
    }
    token.map(Token)
}

/// Hands the token back for `window`, ending the launch. A failure only costs the busy cursor its
/// timeout, so it is reported and otherwise ignored.
pub fn complete(token: Token, window: &(impl HasWindowHandle + HasDisplayHandle)) {
    let (Ok(win), Ok(display)) = (window.window_handle(), window.display_handle()) else {
        return;
    };
    let result = match (display.as_raw(), win.as_raw()) {
        (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(w)) => {
            // Safety: both pointers belong to the live root window, which outlives this call.
            unsafe { wayland::activate(&token.0, d.display.as_ptr(), w.surface.as_ptr()) }
        }
        (_, RawWindowHandle::Xlib(w)) => x11::remove(&token.0, w.window as u32),
        (_, RawWindowHandle::Xcb(w)) => x11::remove(&token.0, w.window.get()),
        _ => Ok(()),
    };
    if let Err(err) = result {
        eprintln!("startup notification not completed: {err}");
    }
}

mod wayland {
    use std::ffi::c_void;
    use wayland_backend::client::{Backend, ObjectId};
    use wayland_client::globals::{registry_queue_init, GlobalListContents};
    use wayland_client::protocol::{wl_registry, wl_surface::WlSurface};
    use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
    use wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::{self, XdgActivationV1};

    struct State;

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
        fn event(
            _: &mut Self,
            _: &wl_registry::WlRegistry,
            _: wl_registry::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<XdgActivationV1, ()> for State {
        fn event(
            _: &mut Self,
            _: &XdgActivationV1,
            _: xdg_activation_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    /// `xdg_activation_v1.activate` on the window's surface, over winit's own display connection
    /// but on a queue of its own, so winit's event handling is not touched.
    ///
    /// Safety: `display` and `surface` must be a live `wl_display` and `wl_surface`.
    pub unsafe fn activate(token: &str, display: *mut c_void, surface: *mut c_void) -> Result<(), String> {
        let conn = Connection::from_backend(unsafe { Backend::from_foreign_display(display.cast()) });
        let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.cast()) }
            .map_err(|e| format!("surface: {e}"))?;
        let surface = WlSurface::from_id(&conn, id).map_err(|e| format!("surface: {e}"))?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn).map_err(|e| e.to_string())?;
        let activation: XdgActivationV1 =
            globals.bind(&queue.handle(), 1..=1, ()).map_err(|e| format!("xdg_activation_v1: {e}"))?;
        activation.activate(token.to_owned(), &surface);
        activation.destroy();
        queue.roundtrip(&mut State).map_err(|e| e.to_string())?;
        Ok(())
    }
}

mod x11 {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{
        AtomEnum, ClientMessageEvent, ConnectionExt, CreateWindowAux, EventMask, PropMode, WindowClass,
    };
    use x11rb::wrapper::ConnectionExt as _;

    /// What winit does with a token given at creation: name it on the window in `_NET_STARTUP_ID`,
    /// then send the `remove` message that ends the launch, in 20-byte `_NET_STARTUP_INFO` chunks.
    pub fn remove(token: &str, window: u32) -> Result<(), String> {
        let (conn, screen) = x11rb::connect(None).map_err(|e| e.to_string())?;
        let err = |e: &dyn std::fmt::Display| e.to_string();
        let atom = |name: &str| -> Result<u32, String> {
            Ok(conn.intern_atom(false, name.as_bytes()).map_err(|e| err(&e))?.reply().map_err(|e| err(&e))?.atom)
        };
        let (id, begin, more) =
            (atom("_NET_STARTUP_ID")?, atom("_NET_STARTUP_INFO_BEGIN")?, atom("_NET_STARTUP_INFO")?);
        conn.change_property8(PropMode::REPLACE, window, id, AtomEnum::STRING, token.as_bytes())
            .map_err(|e| err(&e))?;

        let root = &conn.setup().roots[screen];
        let sender = conn.generate_id().map_err(|e| err(&e))?;
        let aux = CreateWindowAux::new().override_redirect(1);
        conn.create_window(0, sender, root.root, -100, -100, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &aux)
            .map_err(|e| err(&e))?;
        let mut message = format!("remove: ID={}", quote(token)).into_bytes();
        message.push(0);
        for (i, chunk) in message.chunks(20).enumerate() {
            let mut data = [0u8; 20];
            data[..chunk.len()].copy_from_slice(chunk);
            let kind = if i == 0 { begin } else { more };
            let event = ClientMessageEvent::new(8, sender, kind, data);
            conn.send_event(false, root.root, EventMask::PROPERTY_CHANGE, event).map_err(|e| err(&e))?;
        }
        conn.destroy_window(sender).map_err(|e| err(&e))?;
        conn.sync().map_err(|e| err(&e))?;
        Ok(())
    }

    /// A value as the startup notification specification quotes it.
    pub(super) fn quote(value: &str) -> String {
        let mut out = String::with_capacity(value.len() + 2);
        out.push('"');
        for c in value.chars() {
            if c == '"' || c == '\\' {
                out.push('\\');
            }
            out.push(c);
        }
        out.push('"');
        out
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn quoting_escapes_quotes_and_backslashes() {
        assert_eq!(super::x11::quote("abc_TIME0"), "\"abc_TIME0\"");
        assert_eq!(super::x11::quote(r#"a"b\c"#), r#""a\"b\\c""#);
    }
}
