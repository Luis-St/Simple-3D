# Brush stroke leaving the mesh

A stroke that leaves the mesh must stop changing anything outside it.

## Preconditions

- The application is started with a new, empty project.
- A mesh sphere is selected and the brush is active.

## Steps

1. Drag a stroke from the sphere into empty space and back.

## Expected result

- Only the parts under the sphere change.
- The whole stroke is one undo step.
