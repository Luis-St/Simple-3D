# Undo after saving and reopening

The undo history belongs to the open document, so a reopened file starts without it.

## Preconditions

- The application is started with a new, empty project.
- A project has unsaved edits.

## Steps

1. Save, close and reopen it.
2. Press Ctrl+Z.

## Expected result

- Nothing is undone, and the undo icon on the EDIT tab is dimmed.
