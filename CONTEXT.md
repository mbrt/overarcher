# Overarcher

The interfaces of a Rust workspace, and how they change, for people and
automation.

## Language

**Interface tier**:
How widely the items of an interface are visible: the user interface, a crate
interface, or an internal interface. An item is in at most one tier of its
crate.

**User interface**:
What the user crate exports, including its re-exports of other crates.

**Crate interface**:
What a library crate of the workspace, other than the user crate, exports.

**Internal interface**:
The items that a crate shares between its modules and does not export.

**Entry**:
The path of an item and its declaration. The path identifies the item across
revisions.

**Actual use**:
A dependency evidenced by how a type uses another element, rather than by what
that type is allowed to access. Accessibility alone is not actual use. Not
implemented yet.
