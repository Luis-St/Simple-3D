# Chamfered box with a chamfer per axis

A chamfer may be given once or per axis, and Edges cut chooses which edges it applies to.

## Preconditions

- The application is started with a new, empty project.

## Steps

1. Add a chamfered box.
2. Set Chamfer given to per axis and set Chamfer along Z to 6.
3. Change Edges cut through its choices.

## Expected result

- The chamfers along Z are visibly larger than along X and Y.
- Edges cut limits the chamfer to the named edges, the others stay sharp.
