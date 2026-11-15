# Move while a heavy evaluation runs

Dragging during a long rebuild must stay responsive and end at the release point.

## Preconditions

- The application is started with a new, empty project.
- A heavy boolean scene is rebuilding.

## Steps

1. Drag one of its operands right away.

## Expected result

- The drag is not blocked.
- The final result matches where the operand was released.
