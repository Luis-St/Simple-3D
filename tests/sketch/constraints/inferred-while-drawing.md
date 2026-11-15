# Constraints inferred while drawing

Drawing a nearly horizontal line or ending on a point infers a constraint, shown by an icon mark.

## Preconditions

- The application is started with a new, empty project.
- A sketch is open on the ground (XY origin plane).

## Steps

1. Draw a nearly horizontal line.
2. Start the next line on its end.
3. Hold Ctrl while drawing another line.

## Expected result

- The first line snaps horizontal and shows a horizontal mark.
- The shared end is marked coincident.
- The status says when Ctrl still inferred a constraint.
