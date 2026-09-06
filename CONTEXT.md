# Overarcher

The structure of a software project, viewed at successive levels of detail, for people and automation.

## Language

**Level**:
A view of an enclosing element and the elements directly within it. Opening one of those elements reveals another level.

**Purity**:
The property of a level being explainable without reaching into the implementation details of its elements. Here, purity concerns abstraction, not the absence of side effects.

**Diagram**:
A visual explanation of structure at a chosen level. Its audience is a human; the underlying structure must also be available to agents and automation.

**Actual use**:
A dependency evidenced by how a type uses another element, rather than by what that type is allowed to access. Accessibility alone is not actual use.
