# Type sizes while drawing

The sizes of a shape can be typed while it is drawn, so that an exact size does not depend on the pointer.

## Preconditions

- The application is started with a new, empty project.
- A sketch is open on the ground (XY origin plane).

## Steps

1. Choose Line, click a point and move the pointer up and to the right.
2. Type 25, press Tab, type 30 and press Enter.
3. Press Esc, choose Rectangle, click a point and move the pointer down and to the right.
4. Type 40, press Tab, type 15 and click.
5. Choose Circle, click a point, type 1x and press Enter.
6. Press Backspace, type 2 and press Enter.
7. Choose Line, click a point, type 50 and press Esc.

## Expected result

- Boxes beside the pointer name the sizes, Length and Angle for the line, Width and Height for the rectangle.
- The preview follows every digit as it is typed.
- The line is 25 mm long at 30 degrees, and a dimension of 25 holds its length.
- The rectangle is 40 by 15 mm on the side the pointer was on, and two dimensions hold its sides.
- The box turns red at 1x, and Enter draws nothing and says that it is not a number.
- The circle then gets a radius of 12 mm.
- Esc drops only the typed 50, and the line still follows the pointer.
