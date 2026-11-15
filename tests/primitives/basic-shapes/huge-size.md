# Very large shapes stay usable

A shape of several metres must still be drawn, framed and measured without precision artefacts.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Type 10000 into all three dimensions.
2. Press F.
3. Orbit and zoom in to a corner.

## Expected result

- The box is framed whole.
- Faces and edges do not flicker or tear at the corner.
- The grid still fades sensibly around the box.
