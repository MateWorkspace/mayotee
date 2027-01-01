mod disabled;
mod s3;

pub use disabled::DisabledAvatarStorage;
pub use s3::{S3AvatarStorage, S3StorageConfig};
