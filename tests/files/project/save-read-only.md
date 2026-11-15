# Save into a read only location

A failed save must be reported and the document must stay unsaved.

## Preconditions

- The application is started with a new, empty project.
- A folder without write permission.

## Steps

1. Save as into that folder.

## Expected result

- An error says the file could not be written.
- The tab still shows unsaved changes.
