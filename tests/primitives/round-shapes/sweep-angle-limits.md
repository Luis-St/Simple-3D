# Sweep angle limits

A sweep of 0 or above 360 degrees has no sensible shape and must be held within range.

## Preconditions

- The application is started with a new, empty project.
- A cylinder is selected.

## Steps

1. Type 0 into Sweep angle.
2. Type 720 into Sweep angle.
3. Type 359.9 into Sweep angle.

## Expected result

- No empty or overlapping solid is produced.
- At 359.9 a thin closed slit is left with two flat faces.
