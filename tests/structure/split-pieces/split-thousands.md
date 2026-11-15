# Split into thousands of pieces

The pieces list is virtualised so a split with thousands of pieces must stay responsive.

## Preconditions

- The application is started with a new, empty project.
- A box of 100 mm is selected and the split tool is open.

## Steps

1. Split into 20 x 20 x 5 cells.
2. Scroll the pieces list.

## Expected result

- The split finishes with a progress shown.
- The list scrolls smoothly and shows at most ten rows at a time.
