# Toolbar in a small window

At the smallest window size the toolbar must not push the viewport out of reach or hide its tabs.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Make the window as small as allowed.
2. Turn the mouse wheel over the toolbar.
3. Click the arrow at the right end of the toolbar, then the one at the left end.

## Expected result

- All five toolbar tabs stay visible.
- The wheel and the arrows scroll the groups sideways, so every group can be reached.
- An arrow is shown only at an end that has more groups beyond it.
- No scroll bar covers the group names.
- The viewport keeps enough room to see and select the box.
