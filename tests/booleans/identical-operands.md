# Two identical shapes on top of each other

Coincident surfaces are the hardest case for a boolean and must not leave slivers.

## Preconditions

- The application is started with a new, empty project.
- Two identical 20 mm boxes at the same position.

## Steps

1. Union them.
2. Change the group to Difference.
3. Change it to Intersection.

## Expected result

- The union is one clean box.
- The difference is empty.
- The intersection is one clean box.
