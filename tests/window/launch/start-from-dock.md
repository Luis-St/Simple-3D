# Starting from the dock

Started from the desktop, the application ends the launch as soon as its window is open,
so the desktop shows no busy cursor after the window has appeared.

## Preconditions

- The application is installed from the deb package and is not running.
- The desktop is GNOME, on Wayland or on X11.

## Steps

1. Start Simple 3D from the dock or the app grid.
2. Type into the first numeric field the window shows, without clicking into the window first.

## Expected result

- The window appears within about a second.
- The busy cursor ends when the window appears and does not stay for several seconds.
- The dock shows the Simple 3D icon as running as soon as the window is open.
- The window has the keyboard focus, so the typed text arrives in the field.
