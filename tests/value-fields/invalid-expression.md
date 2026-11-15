# An invalid expression

A field must never commit a value it cannot read, so the shape stays valid.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Type 2+*3 into Width (X) and press Enter.

## Expected result

- The field keeps its old value and the box is unchanged.
- No error dialog blocks further work.
