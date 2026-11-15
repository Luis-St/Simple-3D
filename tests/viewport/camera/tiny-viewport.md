# A viewport with almost no area

Shrinking the viewport to nearly nothing must not break panning or the camera.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Widen the docks until the viewport is a few pixels wide.
2. Pan in it.
3. Shrink the docks back.

## Expected result

- The box is shown again as before.
- The view centre was not thrown away.
