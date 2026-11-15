# Booleans nested in booleans

Booleans can be nested arbitrarily, and every level must be evaluated in the right order.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Build a difference of a box and a sphere.
2. Group that difference with a cylinder as a union.
3. Put the union into an intersection with a large box that cuts off its top.

## Expected result

- Each level shows the expected shape when the inner groups are selected.
- The final result is the union of the drilled box and the cylinder, cut flat at the top.
