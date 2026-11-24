# Revolve as a cut

Result Cut removes a revolved shape from the model.

## Preconditions

- The application is started with a new, empty project.
- A box and a sketch region on one of its faces exist.
- The region reaches past the edge of the face.

## Steps

1. Revolve the region about one of its long sides, picking it where it hangs over the edge.

## Expected result

- Result reads Cut by itself, because the region lies on the box.
- A round groove is cut into the box.
