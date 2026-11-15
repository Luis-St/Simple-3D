# Open recent with a missing file

A recent entry whose file was deleted must be handled without a crash.

## Preconditions

- The application is started with a new, empty project.
- A project in the recent list has been deleted on disk.

## Steps

1. Open it from Open recent.

## Expected result

- A message says it cannot be found.
- The entry is removed or marked.
- Clear the list empties it.
