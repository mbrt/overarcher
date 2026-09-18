pub const fn one() -> u8 { 1 }
pub const fn two() -> u8 { 2 }

macro_rules! pick { () => { one() } }
pub const fn module_before() -> u8 { pick!() }
macro_rules! pick { () => { two() } }
pub const fn module_after() -> u8 { pick!() }

pub const fn local_scope() -> (u8, u8) {
    macro_rules! local { () => { one() } }
    let before = local!();
    macro_rules! local { () => { two() } }
    (before, local!())
}

pub const fn nested_scope() -> (u8, u8) {
    macro_rules! nested { () => { one() } }
    const fn nested_before() -> u8 { nested!() }
    macro_rules! nested { () => { two() } }
    const fn nested_after() -> u8 { nested!() }
    (nested_before(), nested_after())
}

macro_rules! stable { () => { one() } }
pub const fn unshadowed_control() -> u8 { stable!() }

#[macro_export]
macro_rules! qualified { () => { $crate::one() } }
pub const fn qualified_control() -> u8 {
    macro_rules! qualified { () => { two() } }
    let _local = qualified!();
    crate::qualified!()
}

#[macro_export]
macro_rules! imported { () => { $crate::one() } }
use crate::imported as forward;
pub const fn before_import_shadow() -> u8 { forward!() }
macro_rules! forward { () => { two() } }
pub const fn after_import_shadow() -> u8 { forward!() }

// Compiler proof of the lexical bindings, independent of analyzer inference.
const _: [(); 1] = [(); module_before() as usize];
const _: [(); 2] = [(); module_after() as usize];
const _: [(); 1] = [(); local_scope().0 as usize];
const _: [(); 2] = [(); local_scope().1 as usize];
const _: [(); 1] = [(); nested_scope().0 as usize];
const _: [(); 2] = [(); nested_scope().1 as usize];
const _: [(); 1] = [(); unshadowed_control() as usize];
const _: [(); 1] = [(); qualified_control() as usize];
const _: [(); 1] = [(); before_import_shadow() as usize];
const _: [(); 2] = [(); after_import_shadow() as usize];
