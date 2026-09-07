pub mod api {
    pub struct Record {
        pub detail: super::detail::Detail,
    }

    impl Record {
        pub fn read(record: Record) -> super::detail::Detail {
            super::detail::Detail::make()
        }
    }
}

pub mod detail {
    pub struct Detail;

    impl Detail {
        pub fn make() -> Detail {
            Detail
        }
    }
}

pub struct Δelta;
