# Drill holes through an object

A hole has to go through the whole object it is drilled in and through nothing else.

## Preconditions

- The application is started with a new, empty project.
- A box exists with a second box directly under it, touching it.

## Steps

1. Press Alt+H and move the pointer over the upper box's top face.
2. Click two places on the face.
3. Press Escape.
4. Move the new group to the side.
5. Press Ctrl+Z three times.

## Expected result

- A circle as wide as the hole follows the pointer on the face.
- Each click makes one hole through the upper box, and the tool stays out after it.
- The lower box has no hole.
- The holes are negative parts in a group named after the box, and move with it.
- Each undo takes back one step, the move and then one hole at a time.
