pub mod google {
    pub mod protobuf {
        pub use prost_types::Timestamp;
    }
}

pub mod mayotee {
    pub mod v1 {
        include!("../gen/rust/mayotee/v1/mayotee.v1.rs");
    }
}
