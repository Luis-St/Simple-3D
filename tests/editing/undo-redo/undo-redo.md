# Undo and redo

Every edit can be undone and redone, and the Edit menu names what is undone.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a box, change its width, then move it.
2. Open the Edit menu.
3. Press Ctrl+Z three times, then Ctrl+Shift+Z three times.

## Expected result

- The Edit menu names the last action in Undo.
- Each undo takes back one step in order.
- Redo restores them all.
