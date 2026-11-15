# Zero and negative scale factors

A scale of 0 flattens a node and a negative one mirrors it, so both must be handled.

## Preconditions

- The application is started with a new, empty project.
- A group is selected.

## Steps

1. Type 0 into Scale (x).
2. Type -1 into Scale (x).

## Expected result

- A factor of 0 is refused.
- A negative factor is refused or mirrors the group with correctly facing faces.
