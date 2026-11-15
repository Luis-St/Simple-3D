# Convert a boolean with an empty result

Converting something with no geometry must not make a broken mesh node.

## Preconditions

- The application is started with a new, empty project.
- A difference that removes everything.

## Steps

1. Convert it to a mesh.

## Expected result

- The command is refused or says there is no geometry.
- The group stays as it was.
