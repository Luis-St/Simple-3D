# The simple toolbar follows the selection

The simple interface shows one row of tools that fit what is selected.

## Preconditions

- The application is started with a new, empty project.
- The interface is set to Simple.

## Steps

1. Add two boxes and select one of them.
2. Select both.
3. Click empty space.
4. Open All tools at the end of the row.

## Expected result

- With one box selected the row offers Rotate, Resize, Mirror, Pattern, Negative, Duplicate and Delete.
- With both selected it offers Union, Difference, Intersection, Group and Align, and leaves out the face tools.
- With nothing selected that group is gone, and the shapes have not moved.
- The row fits a window 1400 pixels wide.
- All tools lists the tools of every advanced tab.
