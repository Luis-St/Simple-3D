# Dragging an operand previews the boolean live

Moving a shape inside a boolean must show the updated result while dragging, without waiting for each frame.

## Preconditions

- The application is started with a new, empty project.
- A plate of 40 x 40 x 4 mm and a cylinder of 10 mm diameter and 20 mm height overlap at the origin.
- Both are grouped as a difference.

## Steps

1. Select the cylinder in the outliner.
2. Drag its move handle along X slowly across the plate.

## Expected result

- The hole moves with the pointer during the drag.
- The dragged cutter is shown as a red shell with red edges.
- Edges of the plate that the cutter passes through are not drawn as black lines over the hole.
- Releasing leaves the hole exactly where the cylinder stopped.
