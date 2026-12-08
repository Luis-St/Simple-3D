# Window group in the Utilities tab

The menu bar is gone, so what only it held must be in the WINDOW group of the Utilities tab.

## Preconditions

- The application is started with a new, empty project.
- At least one file was saved before, so the recent list is not empty.

## Steps

1. Open the UTILITIES tab and look at the FILE and WINDOW groups.
2. Click the open recent icon and pick the first file.
3. Open a second document, then click the previous tab and next tab icons.
4. Click the panels icon, open Outliner and choose the other side, then choose Rolled up.
5. Click the close tab icon.
6. Point at the move icon at the far left.

## Expected result

- FILE holds an open recent icon between open and save.
- WINDOW holds close tab, previous tab, next tab and panels, but no close window or quit,
  which the window manager and their shortcuts cover.
- The open recent dropdown lists the recent files by name with their path in the tooltip,
  followed by Clear the list.
- The open recent icon is dimmed when the recent list is empty.
- The previous tab and next tab icons switch documents and are dimmed with one document open.
- The panels dropdown marks the side each panel is on, moves the outliner, and rolls it up.
- The move tooltip explains Alt, Shift and Ctrl while dragging.
