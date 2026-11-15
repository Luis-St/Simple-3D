# Several documents in tabs

Each tab holds its own model, selection, undo history and camera.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a box and press Ctrl+N.
2. Add a sphere in the second tab.
3. Press Ctrl+Tab and Ctrl+Z.

## Expected result

- New opens a second tab.
- Ctrl+Tab walks between the tabs.
- Undo in the first tab only affects the box.
