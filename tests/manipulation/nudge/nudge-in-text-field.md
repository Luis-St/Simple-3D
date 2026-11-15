# Arrow keys in a text field do not nudge

While a value field has focus, the arrow keys belong to the field and must not move the selection.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Click into Width (X).
2. Press Left and Right.

## Expected result

- The text cursor moves in the field.
- The box does not move.
