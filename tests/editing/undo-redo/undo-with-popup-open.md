# Undo while a tool popup is open

Undo while a tool is open must not leave the tool working on a node that no longer exists.

## Preconditions

- The application is started with a new, empty project.
- A mesh was just converted and the simplify tool is open on it.

## Steps

1. Press Ctrl+Z.

## Expected result

- The tool closes or says the mesh is no longer there.
- No crash occurs.
