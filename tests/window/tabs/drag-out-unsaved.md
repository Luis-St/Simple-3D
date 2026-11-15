# Drag out a tab with unsaved changes

Moving a tab to another window must keep its unsaved changes and undo history.

## Preconditions

- The application is started with a new, empty project.
- A tab with unsaved edits.

## Steps

1. Drag it into a window of its own.
2. Undo there.
3. Close that window.

## Expected result

- Undo works in the new window.
- Closing asks about the unsaved changes.
