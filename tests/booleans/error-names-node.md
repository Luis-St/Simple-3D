# A failing boolean names its own node

When a boolean cannot be evaluated, the error has to point at that node while the rest still previews.

## Preconditions

- The application is started with a new, empty project.
- A project contains a boolean that fails, for example one with an empty or broken imported mesh.

## Steps

1. Look at the outliner and the viewport.
2. Open Export with Ctrl+E.

## Expected result

- The failing boolean's row is marked with the error in the outliner.
- The other objects are still drawn in the viewport.
- Export refuses while the error stands and says why.
