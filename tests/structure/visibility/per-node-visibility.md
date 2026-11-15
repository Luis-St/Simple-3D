# Visibility is a property of each node

One shape can be a ghost while another is hidden, so the states must not affect each other.

## Preconditions

- The application is started with a new, empty project.
- Three boxes exist.

## Steps

1. Make the first a ghost, hide the second, leave the third visible.
2. Save and reopen the project.

## Expected result

- Each box shows its own state.
- The states are the same after reopening.
