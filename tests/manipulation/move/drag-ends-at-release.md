# A drag ends where the button comes up

The result of a drag must be where the pointer was released, not where an earlier frame left it.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Drag the X arrow quickly and release while the pointer still moves.

## Expected result

- The box stops under the pointer at release.
- The position field matches what the viewport shows.
