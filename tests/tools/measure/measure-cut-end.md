# Measure a body cut by a negative part

A negative part shortens the visible body, so its cut end is measured and not the end that was cut away.

## Preconditions

- The application is started with a new, empty project.
- A box stands at the top level of the scene, in no group.
- A second box overlaps one end of it and is a negative part.

## Steps

1. Press M and hold Ctrl.
2. Click a corner of the cut end and the matching corner of the far end.
3. Point at where the cut away corner used to be.

## Expected result

- The cut end's corners and edges are caught and marked.
- The distance is the length of the visible body.
- Nothing is caught where the body was cut away.
