# A boolean group with no children

An empty boolean has nothing to evaluate and must not count as an error that blocks export.

## Preconditions

- The application is started with a new, empty project.
- A box exists.

## Steps

1. Add an empty group and set its operation to Difference.
2. Open Export.

## Expected result

- The empty group is drawn as nothing.
- The properties say there is nothing to cut.
- The box can still be exported.
