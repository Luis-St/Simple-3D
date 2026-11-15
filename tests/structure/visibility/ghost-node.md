# Show a node as a ghost

A ghost is out of the model but drawn translucent, which is what a cutter needs while it is positioned.

## Preconditions

- The application is started with a new, empty project.
- A plate and a cylinder overlap.

## Steps

1. Select the cylinder and set Visibility to Ghost in the properties panel.
2. Orbit around it.

## Expected result

- The cylinder is drawn as a translucent shell.
- The plate is drawn solid through and behind it.
- The cylinder does not take part in the model, so no union seam is visible.
