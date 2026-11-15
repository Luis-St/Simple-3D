# Edges near the crease threshold

Edges just below and above 30 degrees must split the shading as expected.

## Preconditions

- The application is started with a new, empty project.
- A mesh of a regular prism with 12 sides (30 degree corners) and one with 16 sides.

## Steps

1. Compare both in shaded with edges.

## Expected result

- The 16 sided prism shades smooth around its side.
- The 12 sided prism is on the threshold and looks consistent around all corners.
