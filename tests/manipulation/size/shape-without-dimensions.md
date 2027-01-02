# Size a shape without dimensions

The size tool rewrites a dimension where a shape has one and scales it where it has none, and says which.

## Preconditions

- The application is started with a new, empty project.
- A torus is added at the origin and is selected.

## Steps

1. Press R and read the popup.
2. Pull the Z handle, then the X handle.
3. Look at the dimensions and at Scale (x).

## Expected result

- The popup says that the torus has no dimension along X and Y and is scaled there.
- Pulling Z changes a dimension and leaves the scale at 1.
- Pulling X leaves the dimensions as they are and changes the first scale factor.
