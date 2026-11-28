# Toolbar icons at their full size

The toolbar icons are drawn at 48 px buttons, one and a half times the first size,
so each must read as its feature without the tooltip.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Look at the icons of the Solid tab.
2. Open the View tab and compare the display mode icons and the view cube icons.
3. Look at the axis icons on the View tab.
4. Zoom into a screenshot of the Solid tab and of the primitive palette.

## Expected result

- Every icon sits centred in its button with the same stroke weight and margin as its neighbours.
- Straight horizontal and vertical lines are sharp, a whole number of pixels wide and not smeared over a soft extra pixel.
- Shaded shows a filled cube without lines, shaded with edges a dimmer cube with its edges,
  and wireframe only edges with the hidden ones dashed.
- The view cubes for back, bottom and left show their dashed hidden edges apart from each other,
  not merged into one spot in the middle.
- The axis icons show the letter X, Y or Z large enough to read, next to the drawn out axis and not on another line.
- Undo and redo show a curved arrow pointing left and right.
- The brush shows a brush whose tip rests on a bump.
- The toolbar is high enough that the group names under the icons are not cut off.
