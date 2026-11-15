# Add a primitive into a group from the outliner

A shape added through the outliner's Add menu lands inside the clicked group,
which is how a group is filled without dragging.

## Preconditions

- The application is started with a new, empty project.
- A group containing one box exists.

## Steps

1. Right click the group row in the outliner.
2. Choose Add and then Cylinder, with Into this group selected.
3. Expand the group row.

## Expected result

- The cylinder is listed as a child of the group, below the box.
- The cylinder is drawn in the viewport and the group's handle moves to the middle of both shapes.
