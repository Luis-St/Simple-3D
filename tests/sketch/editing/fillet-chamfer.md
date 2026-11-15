# Fillet and chamfer a corner

Fillet rounds and chamfer cuts a corner where exactly two lines meet.

## Preconditions

- The application is started with a new, empty project.
- A sketch is open on the ground (XY origin plane).

## Steps

1. Draw a rectangle.
2. Fillet one corner with radius 3.
3. Chamfer another with distance 2.
4. Try a fillet radius larger than the lines.

## Expected result

- The first corner is rounded and the second cut.
- A too large radius is refused with a message.
