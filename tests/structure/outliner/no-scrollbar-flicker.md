# The outliner does not flicker

A long tree must scroll steadily without switching between scrollbars.

## Preconditions

- The application is started with a new, empty project.
- A project with 60 nodes exists.

## Steps

1. Resize the dock so the tree just fits and then just does not fit.
2. Scroll the tree.

## Expected result

- One scrollbar appears when needed and stays steady.
- Rows do not jump while scrolling.
