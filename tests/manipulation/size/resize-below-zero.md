# Resize a face through the opposite face

Dragging a face past the opposite face must not give a negative size.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Drag the +X face handle past the -X face.

## Expected result

- The width stops at the smallest allowed size.
- The box is never drawn inside out.
