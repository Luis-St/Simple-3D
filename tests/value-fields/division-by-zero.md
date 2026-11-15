# Division by zero

A field must never commit a value it cannot read, so the shape stays valid.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Type 10/0 into Width (X) and press Enter.

## Expected result

- No infinite or empty value is committed, the old value stays.
- No error dialog blocks further work.
