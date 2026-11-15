# Drag a handle out of the window

A drag that leaves the window must end cleanly when the button is released outside.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Start dragging the X arrow.
2. Move the pointer outside the window and release there.
3. Move the pointer back.

## Expected result

- The box stays where the drag ended.
- The handle is no longer held when the pointer returns.
- One undo step was added.
