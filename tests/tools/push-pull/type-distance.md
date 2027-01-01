# Type the push/pull distance

The push/pull popup takes the distance as a number, so that an exact distance does not depend on the pointer.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Press P and click the top face.
2. Type 12.5 and press Enter.
3. Click the top face, type -5 and click Apply.
4. Click the top face, type 10, then drag the top of the green solid up and release.
5. Click the top face, press Esc twice.

## Expected result

- The Push / pull popup opens with P and names the clicked face, which is tinted.
- The distance field takes the number without being clicked first.
- The solid is shown while the number is typed, green with Add and red with Cut.
- The box grows by 12.5 mm, then loses 5 mm.
- The drag goes on from 10 mm and is applied on release.
- The first Esc leaves the field, the second lets the face go, and the box is unchanged.
