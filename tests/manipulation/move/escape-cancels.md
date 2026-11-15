# Escape during a drag puts everything back

A drag can be abandoned with Escape, which must restore every moved object.

## Preconditions

- The application is started with a new, empty project.
- Two boxes are selected.

## Steps

1. Start dragging the move handle.
2. Press Escape before releasing.

## Expected result

- Both boxes jump back to where they were.
- No undo step is added.
