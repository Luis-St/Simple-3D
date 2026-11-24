# Very small shapes stay exact

Small printed details such as 0.1 mm pins must still evaluate and show their exact size.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Type 0.1 into all three dimensions.
2. Press F to frame the box.
3. Switch on the bounding box with B.

## Expected result

- The box is drawn as a closed cube after framing.
- Framing fills the viewport with the box, so the three bounding box labels can be read apart without zooming.
- The bounding box reads 0.1 x 0.1 x 0.1 mm.
