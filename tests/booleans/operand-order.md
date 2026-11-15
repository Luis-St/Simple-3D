# The first child is the base of a difference

In a difference the first child is the base and the rest are cutters,
so reordering the children changes the result.

## Preconditions

- The application is started with a new, empty project.
- A plate of 40 x 40 x 4 mm and a cylinder of 10 mm diameter and 20 mm height overlap at the origin.
- Both are grouped and the group's operation is Difference.

## Steps

1. Select the cylinder and move it up among its siblings with Ctrl+Up.
2. Look at the result.

## Expected result

- After reordering, the plate is cut out of the cylinder instead of the other way round.
- The outliner marks which child is the base and which are cutters.
