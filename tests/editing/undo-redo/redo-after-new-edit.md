# A new edit clears redo

After undoing, a new edit starts a new branch and the old redo steps are gone.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Change the width, undo, then change the height.
2. Open the EDIT tab and look at the redo icon.

## Expected result

- The redo icon is dimmed.
