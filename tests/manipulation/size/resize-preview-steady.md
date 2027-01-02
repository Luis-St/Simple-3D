# The preview stays steady while resizing

The new shape is calculated a little behind the pointer, and nothing may jump until it arrives.

## Preconditions

- The application is started with a new, empty project.
- A plate and a box that is a negative part overlap in a group.

## Steps

1. Select the negative box, press R and drag its +X face quickly out, back past its first size and in.
2. Do the same with the plate.

## Expected result

- The side across from the pulled one stands still the whole time.
- The red shell of the negative box stays on the hole it cuts.
- Nothing jumps when the drag passes the first size or when the button is released.
