# Undo and redo

Every edit can be undone and redone, and the tooltip of the undo icon names what is undone.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a box, change its width, then move it.
2. Open the EDIT tab and point at the undo icon.
3. Press Ctrl+Z three times, then Ctrl+Shift+Z three times.

## Expected result

- The tooltip of the undo icon names the last action.
- Each undo takes back one step in order.
- Redo restores them all.
