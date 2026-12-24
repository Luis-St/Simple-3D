# Visual test cases

This folder holds manual test cases that are carried out in the running application and judged by eye.
They complement `cargo test --workspace`,
because a passing suite has missed bugs that only showed in the real window.

## Layout

Each feature has a folder of its own, and a sub feature has a folder inside its feature's folder.
A folder only holds the test cases of its own feature, so a test is found by walking the feature tree.
Each test case is one Markdown file named after what it checks.

| Folder | Feature |
| --- | --- |
| `primitives` | Adding shapes, where they land, every primitive's parameters and the primitive library |
| `booleans` | Union, difference, intersection, hull, operand order and negative parts |
| `structure` | Groups, components, visibility, colour, converting to a mesh, split pieces and the outliner |
| `manipulation` | Move, rotate, resize and scale handles, multi selection, nudging and duplicating |
| `editing` | Undo, redo, the clipboard and deleting |
| `value-fields` | Expressions, units, deltas, scrubbing and committing in numeric fields |
| `snapping` | Snapping to corners, edges, grid lines and other bodies |
| `tools` | Mirror, align and distribute, measure, holes, push/pull, round and bevel, section view, cut on a face, workplanes, origin planes, revolve and pattern |
| `sketch` | Sketch planes, drawing and editing tools, constraints, dimensions, selection, grid and view |
| `mesh` | Simplify, reassemble, mesh functions, the brush and smooth shading |
| `viewport` | Camera, orientation cube, grid and axes, display modes, bounding box, selection highlight and the GPU renderer |
| `window` | Launching from the desktop, the simple and the advanced interface, the command search, toolbar, docks, tabs and windows, status bar, dialogs and in-place popups |
| `keymap` | Presets, rebinding and conflicts |
| `files` | Project files, portable mode, export and import |

## Test case format

Every test case has the same four parts, so a run can be recorded the same way for each one.

- Preconditions: the state the application is put into before the first step
- Steps: what is done, in order
- Expected result: what has to be seen, each point checked on its own

Shortcuts in the steps are those of the Simple 3D default keymap preset,
because that is the preset a new installation starts with.
A test passes only when every point of its expected result is seen.

## Running a test case

The dev build is started with `./run.sh`, which builds it and opens the application.
A release build from `cargo run --release -p simple3d-app` behaves the same and is closer to what is shipped.
Each test starts from a new, empty project unless its preconditions say otherwise,
so that state left over from an earlier test cannot change the result.
The window is switched to Advanced at the right end of the toolbar unless the preconditions say Simple,
because a new installation starts in Simple and most tests use tabs and panels that only Advanced shows.
