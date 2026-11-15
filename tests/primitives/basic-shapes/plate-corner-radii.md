# Plate with a radius per corner

A plate can round each corner on its own, and every corner field must only move its own corner.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a plate.
2. Set Back left radius to 10 and leave the other three at 0.
3. Set Corner radius back to a single value for all corners through Corners.

## Expected result

- Only the back left corner (-X +Y) is rounded, the other three stay square.
- With one radius for all corners all four are rounded alike.
