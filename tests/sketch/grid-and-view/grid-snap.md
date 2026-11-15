# Sketch grid snapping

The 1 mm sketch grid only snaps while the snap key is held, and the snap mark shows where a click lands.

## Preconditions

- The application is started with a new, empty project.
- A sketch is open on the ground (XY origin plane).

## Steps

1. Draw a line without Ctrl.
2. Draw a line with Ctrl held.

## Expected result

- Without Ctrl the ends land exactly under the pointer.
- With Ctrl they land on grid points and a snap mark is shown.
- Heavier lines are drawn at the grid spacing.
