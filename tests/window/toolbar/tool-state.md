# Icons show the held tool and what cannot run

The toolbar must light the tool that is in force and dim what the selection does not allow,
as the old rail did.

## Preconditions

- The application is started with a new, empty project.
- Two boxes are added and nothing is selected.

## Steps

1. Point at Union in the COMBINE group.
2. Select both boxes and click Rotate in the TRANSFORM group.
3. Click Union.

## Expected result

- With nothing selected, Union, Difference, Intersection and Group are dimmed, and the Union tooltip says why.
- After step 2 the Rotate icon is filled in amber and the rotate handles are shown.
- After step 3 the two boxes are in one union group, which is selected.
- Hovering an icon shows its name, its shortcut and what it does.
