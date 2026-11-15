# Move along an axis with the handle

The move handle rewrites the position, and a completed drag is one undo step.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Press W for the move tool.
2. Drag the red X arrow by about 30 mm.
3. Release and press Ctrl+Z.

## Expected result

- The box follows the pointer only along X.
- The position X field shows the new value after release.
- One undo puts the box back at the origin.
