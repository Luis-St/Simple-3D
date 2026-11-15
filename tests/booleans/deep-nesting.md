# Deeply nested booleans

Many levels of nesting must evaluate without stalling, and an edit deep inside must update the whole chain.

## Preconditions

- The application is started with a new, empty project.
- Ten nested groups alternate union and difference down to one box at the bottom.

## Steps

1. Change the width of the box at the bottom.

## Expected result

- The result updates within a moment.
- The status bar shows the rebuild time.
- No level reports an error.
