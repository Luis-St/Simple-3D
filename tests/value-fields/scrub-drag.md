# Drag a field to scrub it

A field is its own slider, fine with Shift and coarse with Ctrl.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Drag the Width field to the right.
2. Drag with Shift held, then with Ctrl held.
3. Click the field without dragging.

## Expected result

- The value changes while dragging and the box follows live.
- Shift changes it in small steps and Ctrl in large ones.
- A click puts the field into typing mode.
