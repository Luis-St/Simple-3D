# Coplanar and touching operands

Coplanar faces and shapes touching at an edge are the normal case and must not leave slivers or holes.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add two 20 mm boxes and move the second to X 20, so they touch face to face.
2. Union them.
3. Move the second box to 20, 20, 0 so they touch at an edge only, and union again.

## Expected result

- The face to face union is one 40 mm long box with no seam drawn across the shared face.
- The edge touching union stays a valid result without missing faces.
- The status bar reports no error.
