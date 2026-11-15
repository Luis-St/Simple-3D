# Import a corrupt file

A damaged model file must be refused with a reason.

## Preconditions

- The application is started with a new, empty project.
- An STL truncated in the middle and a 3MF with a broken archive.

## Steps

1. Import each.

## Expected result

- Each is refused with a message naming the problem.
- Nothing half read is added.
