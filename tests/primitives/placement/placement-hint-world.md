# The placement hint is in world coordinates

The hint showing where a shape lands must use world coordinates, even when a moved group is selected.

## Preconditions

- The application is started with a new, empty project.
- A group is moved to 50, 0, 0 and selected.
- Add at is set to Origin.

## Steps

1. Hover the Box tile and read the placement hint.
2. Add the box.

## Expected result

- The hint names the world position, not the position in the group's coordinates.
- The box appears where the hint said.
