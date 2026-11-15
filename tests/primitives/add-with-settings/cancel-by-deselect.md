# Deselecting the template cancels the add

A click in the viewport must not silently add the shape, and deselecting the template is defined to cancel it.

## Preconditions

- The application is started with a new, empty project.
- A box exists, and Add with settings is open for a cylinder.

## Steps

1. Click on the existing box in the viewport.
2. Click an empty spot of the outliner so that nothing is selected.

## Expected result

- While the popup is open, a viewport click leaves the selection alone and the template stays.
- Deselecting the template closes the popup and adds nothing to the outliner.
