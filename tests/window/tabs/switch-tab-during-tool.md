# Switch tabs while a tool is open

A tool working on one document must not act on another after switching tabs.

## Preconditions

- The application is started with a new, empty project.
- Two tabs, and Cut on a face is open in the first.

## Steps

1. Switch to the second tab and click a face there.

## Expected result

- The cut does not act across documents.
- If needed, the status says the cut was for another document.
