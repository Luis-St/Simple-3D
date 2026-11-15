# A round radius larger than the edge allows

A radius that does not fit the faces must be refused rather than give a broken solid.

## Preconditions

- The application is started with a new, empty project.
- A box of 10 mm exists.

## Steps

1. Pick one edge, set Radius to 20 and Apply.

## Expected result

- The tool refuses or limits the radius with a message.
- The box stays a valid solid.
