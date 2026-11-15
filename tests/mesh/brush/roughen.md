# Brush: roughen

The roughen brush mode changes the surface under a circle following the pointer.

## Preconditions

- The application is started with a new, empty project.
- A sphere of 40 mm has been converted to a mesh and is selected.

## Steps

1. Press Alt+B.
2. Set Mode to roughen.
3. Drag one stroke across the sphere.
4. Press Ctrl+Z.

## Expected result

- A circle follows the pointer on the surface.
- A noise pattern roughens the surface but never piles up past its height.
- Detail is added under the stroke where needed.
- One undo takes back the whole stroke.
