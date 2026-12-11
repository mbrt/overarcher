# Overarcher

The structure of a Rust workspace at successive levels of detail, and how it
changes, for people and automation. The goals and the plan are in
[docs/design.md](docs/design.md).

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

**Element**:
A workspace, package, crate, module, type, function, or member. Each element
except the workspace has one parent, so the elements form the containment
tree. A package can hold several crates, so a package is not a crate.

**Actual use**:
A dependency evidenced by how a type uses another element, rather than by what
that type is allowed to access. Accessibility alone is not actual use. A
re-export, an import, or a Cargo dependency is not actual use either. Not
implemented yet.

**Seam**:
A boundary between two crates, or between two modules of one crate. A seam
report lists the actual uses that cross it.

**Level**:
A view of one element and the elements directly inside it, with the actual
uses between them. Opening one of those elements shows another level. Not
implemented yet.

**Purity**:
The property of a level that you can explain through the interfaces of its
elements, without reading their implementations. Purity concerns abstraction,
not the absence of side effects.

**Intended interface**:
The items and contracts that callers are meant to rely on at a boundary, and
who said so. Declared visibility is one source of intent. An inferred
interface is never a user declaration.

**Finding**:
An assessment that an actual use reaches past an intended interface, with the
use, the interface, and the reason. A use with no recorded intent stays
unclassified, and is not a finding.

**Coverage**:
What a report could and could not analyze, for one analysis configuration. A
report with a gap is partial. A missing use is not proof of purity.

**Diagram**:
A visual explanation of structure at a chosen level. Its audience is a human;
the underlying structure must also be available to agents and automation. Not
implemented yet.
