# GPU renderer not available

If the driver refuses the GPU renderer, the viewport must say so and draw in software.

## Preconditions

- The application is started with a new, empty project.
- A machine or run without a working OpenGL driver, for example a nested X server.

## Steps

1. Pick the GPU renderer in the footer.

## Expected result

- A message says the GPU renderer is not available and why.
- The viewport keeps drawing in software.
