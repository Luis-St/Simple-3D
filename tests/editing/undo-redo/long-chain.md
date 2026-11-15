# A long undo chain across tools

Undo must walk back through edits of many different tools in the right order.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a box, resize it, round an edge, pattern it, colour the pattern and section the view.
2. Undo every step, then redo every step.

## Expected result

- Each undo takes back exactly one step.
- After all redos the scene equals the state before undoing.
