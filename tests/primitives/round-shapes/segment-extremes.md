# Lowest and highest segment counts

Segment overrides at their limits must still give valid shapes and must not stall the application.

## Preconditions

- The application is started with a new, empty project.
- A cylinder is selected.

## Steps

1. Set its segment override to the lowest allowed value.
2. Set it to the highest allowed value.
3. Orbit around it.

## Expected result

- At the lowest value the cylinder is a coarse but closed prism.
- At the highest value it is smooth and the viewport stays responsive.
- The triangle count in the properties follows the segment count.
