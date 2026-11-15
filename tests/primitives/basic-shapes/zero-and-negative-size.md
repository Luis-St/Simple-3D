# Zero and negative dimensions are refused

A shape with no size or a negative size cannot be a solid, so the field must not accept it.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Type 0 into Width (X) and press Enter.
2. Type -5 into Width (X) and press Enter.
3. Scrub Width (X) far to the left.

## Expected result

- The box never becomes flat or inside out.
- The field keeps a positive value or returns to the last valid one.
- Scrubbing stops at the smallest allowed size.
