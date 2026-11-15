# Smooth shading with crease edges

Mesh bodies are shaded smooth, split at creases sharper than 30 degrees, on both renderers.

## Preconditions

- The application is started with a new, empty project.
- A mesh of a cylinder and a refined mesh exist.

## Steps

1. Look at them in shaded with edges.
2. Switch to the GPU renderer and compare.

## Expected result

- The round side is smooth and shows no facet bands.
- The top rim stays sharp with an edge line.
- No edge lines cross the gentle curves.
- Both renderers look the same.
