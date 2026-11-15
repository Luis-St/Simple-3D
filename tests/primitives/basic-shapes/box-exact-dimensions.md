# Box dimensions are exact

Typed dimensions must come out exactly, since the whole application is built around exact metric sizes.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a box.
2. Type 40 into Width (X), 25 into Depth (Y) and 10 into Height (Z).
3. Switch on the bounding box with B and read its size.

## Expected result

- The box changes size immediately after each value is committed.
- The bounding box reads 40 x 25 x 10 mm.
- The box still stands on the ground plane.
