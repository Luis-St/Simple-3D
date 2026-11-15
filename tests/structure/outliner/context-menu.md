# Context menu shows only what applies

The outliner's context menu lists only the actions available for the clicked row.

## Preconditions

- The application is started with a new, empty project.
- A box, a group and a mesh exist.

## Steps

1. Right click each of the three rows and compare the menus.

## Expected result

- The group offers New component and Operation, the box does not.
- Mesh actions such as Simplify appear only for the mesh.
- No entry is shown disabled for a node it does not apply to.
