# A component cannot be placed inside itself

Placing a component into its own tab would be an endless loop and must be refused.

## Preconditions

- The application is started with a new, empty project.
- A component tab is open.

## Steps

1. Try to add that same component from the Components entry of the Add menu in the outliner's context menu.

## Expected result

- The entry is not offered or the status bar says that a component cannot be placed inside itself.
