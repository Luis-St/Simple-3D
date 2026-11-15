# A comma as decimal separator

A field must never commit a value it cannot read, so the shape stays valid.

## Preconditions

- The application is started with a new, empty project.
- A box is added at the origin with its default size.

## Steps

1. Type 2,5 into Width (X) and press Enter.

## Expected result

- The value is read as 2.5, or refused, but never as 25 or 2.
- No error dialog blocks further work.
