# Tube and ring walls

A tube or ring is given by inner and outer diameter or a wall, and must never be built inside out.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a tube.
2. Switch Wall given as to wall thickness and set 3.
3. Switch back and type an inner diameter larger than the outer one.
4. Add a ring and repeat.

## Expected result

- The wall is 3 mm thick when given as a thickness.
- An inner diameter past the outer one is not accepted as an inside out tube.
- The ring behaves the same and is a thin tube of its thickness.
