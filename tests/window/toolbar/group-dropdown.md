# Open the dropdown under an icon

An icon starts its tool on the default, and the chevron at its bottom opens the other ways to start it,
so the common case stays one click and nothing is listed twice.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Click the Box icon of the SOLID tab above its chevron.
2. Click the chevron at the bottom of the Box icon.
3. Click Slab.
4. Right-click the Cylinder icon, then press Escape.
5. Click CREATE below the icons.

## Expected result

- Step 1 adds a box of 20 x 20 x 20 mm and opens no dropdown.
- Step 2 opens a dropdown directly below the Box icon.
  It lists Default first, then the presets, each with its size right aligned.
- Step 3 adds a box of 100 x 100 x 5 mm and closes the dropdown.
- Step 4 opens the dropdown of the Cylinder icon and closes it again.
- Step 5 does nothing, because the group names are captions only.
- Icons without other ways to start them, such as Sketch and Push / pull, have no chevron.
