# Switch to the GPU renderer

The GPU renderer is a choice in the footer and the software renderer is what it falls back to.

## Preconditions

- The application is started with a new, empty project.
- A scene with booleans and colours exists.

## Steps

1. Open the renderer dropup in the footer and pick the GPU renderer.
2. Compare the frame with the software renderer.

## Expected result

- The scene looks the same on both renderers, colours, edges and grid included.
- If the driver refuses, the viewport says so and keeps drawing in software.
