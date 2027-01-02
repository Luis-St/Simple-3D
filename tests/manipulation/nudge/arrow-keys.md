# Nudge with the arrow keys

Arrow keys and Page Up or Page Down step the selection by the move step, defaulting to 1 mm.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Click into the viewport and press Right three times.
2. Press Page Up once.
3. Hold Right for a second and press Ctrl+Z.
4. Press R and then Up.

## Expected result

- The box moves 3 mm along X and 1 mm along the third axis.
- Holding the key keeps stepping.
- One undo takes back the whole held nudge.
- With the resize tool only the side chosen under Moves in its popup moves, by 1 mm.
