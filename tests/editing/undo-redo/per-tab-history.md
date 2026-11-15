# Each tab has its own history

Undo in one tab must never change another tab.

## Preconditions

- The application is started with a new, empty project.
- Two tabs with edits are open.

## Steps

1. Undo in the second tab.
2. Switch to the first tab.

## Expected result

- The first tab is unchanged.
