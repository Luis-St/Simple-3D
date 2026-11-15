# Delete a group but keep its children

Deleting a group asks whether the children go too, so a group can be dissolved without losing its shapes.

## Preconditions

- The application is started with a new, empty project.
- A group of two boxes exists.

## Steps

1. Select the group and press Delete.
2. Choose Keep the children.
3. Undo and delete again choosing Delete the children too.

## Expected result

- Keep the children leaves both boxes in place at the level the group was at.
- Delete the children too removes everything.
- Undo restores the group exactly.
