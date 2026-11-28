# Start a tool on a preset

A preset opens its tool with the numbers already set,
and changes a tool that is already open without dropping what was picked.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size and is selected.

## Steps

1. Open the dropdown of the round and bevel icon in the MODIFY group and click Large chamfer.
2. Click a top edge of the box.
3. Open the same dropdown and click Small round.
4. Click Cancel in the window of the tool.
5. Open the dropdown of the pattern icon and click Circular.
6. Open the MESH tab and open the dropdown of the simplify icon.

## Expected result

- Step 1 opens the Round and bevel window on Chamfer with a distance of 3 mm.
- Step 3 switches the window to Round with a radius of 1 mm, and the edge stays picked.
- Step 5 wraps the box in a pattern of the kind Circular.
- In step 6 the icon, its chevron and every entry of the dropdown are dimmed, because no mesh is selected.
