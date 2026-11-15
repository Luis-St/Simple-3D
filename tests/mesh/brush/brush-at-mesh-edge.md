# Brush at the edge of an open mesh

A stroke over the border of an open mesh must not tear it.

## Preconditions

- The application is started with a new, empty project.
- An open mesh is selected and the brush is active.

## Steps

1. Raise across the open border with Keep open edges on, then off.

## Expected result

- With the option on the border does not move.
- With it off the border moves but no holes appear.
