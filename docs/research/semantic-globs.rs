#![allow(dead_code, unused_imports)]

mod definitions {
    pub struct PrivateImport;
    pub(crate) struct RestrictedImport;
    pub enum Choice {
        Variant,
    }
    pub struct Named;
    pub mod nested {
        pub struct ThroughModule;
    }
}

mod private_import {
    use crate::definitions::*;
    pub fn observe_private() -> PrivateImport {
        PrivateImport
    }
}

mod restricted_import {
    pub(crate) use crate::definitions::*;
    pub fn observe_restricted() -> RestrictedImport {
        RestrictedImport
    }
}

mod enum_import {
    use crate::definitions::Choice::*;
    pub fn observe_variant() -> crate::definitions::Choice {
        Variant
    }
}

mod named_after_glob {
    pub use crate::definitions::*;
    pub use Named as Renamed;
}

mod source_after_glob {
    pub use crate::definitions::*;
    pub use nested::*;
}

mod through_named_glob {
    pub use crate::named_after_glob::*;
}

pub fn observe_named() -> named_after_glob::Renamed {
    named_after_glob::Renamed
}

pub fn observe_propagated_name() -> through_named_glob::Renamed {
    through_named_glob::Renamed
}

pub fn observe_source() -> source_after_glob::ThroughModule {
    source_after_glob::ThroughModule
}

mod explicit_shadow {
    use crate::definitions::*;
    pub struct Named;
    pub fn observe_shadow() -> Named {
        Named
    }
}
