# Type a size and move only one side

A typed size pulls no handle, so the popup chooses per axis which side it moves.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Press R and type 0.6 into the Z size of the popup.
2. Undo, choose -Z under Moves and type 0.6 again.
3. Undo, put the box in a group and repeat both steps with the group selected.

## Expected result

- With +Z chosen, the top comes down and the bottom stays where it was.
- With -Z chosen, the bottom comes up and the top stays where it was.
- The box is exactly 0.6 mm tall each time.
