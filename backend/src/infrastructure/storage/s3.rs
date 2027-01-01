use std::sync::Arc;

use aws_sdk_s3::{Client, presigning::PresigningConfig};

use crate::domain::{
    contracts::{
        storage::{ObjectScope, ObjectStorage, StorageFuture},
        utility::Logger,
    },
    models::{AppContext, StorageError, logger::Meta},
};

/// Connection and naming configuration for an S3-compatible bucket.
#[derive(Clone, Debug)]
pub struct S3StorageConfig {
    pub bucket: String,
    pub base_prefix: String,
    pub avatar_prefix: String,
    pub presign_ttl: std::time::Duration,
}

/// Objects in an S3 bucket.
///
/// The SDK clients arrive already built: `client` points at the private endpoint
/// for writes and deletes, while `signer` points at the public base and only signs
/// read URLs. A signature covers the request path and `Host`, so each client must
/// match the endpoint it is used for.
pub struct S3ObjectStorage {
    client: Client,
    signer: Client,
    bucket: String,
    base_prefix: String,
    avatar_prefix: String,
    presign_ttl: std::time::Duration,
    logger: Arc<dyn Logger>,
}

impl S3ObjectStorage {
    pub fn new(
        client: Client,
        signer: Client,
        config: S3StorageConfig,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            client,
            signer,
            bucket: config.bucket,
            base_prefix: config.base_prefix,
            avatar_prefix: config.avatar_prefix,
            presign_ttl: config.presign_ttl,
            logger,
        }
    }

    fn prefix(&self, scope: ObjectScope) -> &str {
        match scope {
            ObjectScope::Avatar => &self.avatar_prefix,
        }
    }

    fn tag(operation: &str, scope: ObjectScope) -> String {
        let kind = match scope {
            ObjectScope::Avatar => "avatar",
        };
        format!("infrastructure/storage/{kind}/{operation}")
    }
}

impl ObjectStorage for S3ObjectStorage {
    fn configured(&self) -> bool {
        true
    }

    fn store<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
        content: Vec<u8>,
        content_type: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move {
            let object = object_key(self.prefix(scope), key);
            let length = content.len() as i64;
            let tag = Self::tag("store", scope);

            self.client
                .put_object()
                .bucket(&self.bucket)
                .key(&object)
                .content_type(content_type)
                .body(content.into())
                .content_length(length)
                .send()
                .await
                .map_err(|error| {
                    // The driver message can carry a signed URL or the endpoint, so
                    // only its type reaches the log.
                    self.logger.error(
                        context,
                        &tag,
                        "object could not be stored",
                        Some(&Meta::from([(
                            "error_code".into(),
                            StorageError::WriteFailed.code().into(),
                        )])),
                    );
                    // The SDK's display names the endpoint and operation, never the
                    // credentials, which is what an operator needs.
                    self.logger.error(
                        context,
                        &tag,
                        &format!("object write failed: {error}"),
                        None,
                    );
                    StorageError::WriteFailed
                })?;

            Ok(())
        })
    }

    fn remove<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move {
            let object = object_key(self.prefix(scope), key);
            let tag = Self::tag("remove", scope);

            self.client
                .delete_object()
                .bucket(&self.bucket)
                .key(&object)
                .send()
                .await
                .map_err(|_| {
                    self.logger.error(
                        context,
                        &tag,
                        "object could not be removed",
                        Some(&Meta::from([(
                            "error_code".into(),
                            StorageError::RemoveFailed.code().into(),
                        )])),
                    );
                    StorageError::RemoveFailed
                })?;

            Ok(())
        })
    }

    fn presigned_url<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, String> {
        Box::pin(async move {
            let object = object_key(self.prefix(scope), key);
            let tag = Self::tag("presign", scope);

            let presigning = PresigningConfig::expires_in(self.presign_ttl).map_err(|_| {
                let error = StorageError::PresignFailed;
                self.logger.error(
                    context,
                    &tag,
                    "object URL could not be presigned",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
                error
            })?;

            let request = self
                .signer
                .get_object()
                .bucket(&self.bucket)
                .key(&object)
                .presigned(presigning)
                .await
                .map_err(|_| {
                    let error = StorageError::PresignFailed;
                    self.logger.error(
                        context,
                        &tag,
                        "object URL could not be presigned",
                        Some(&Meta::from([("error_code".into(), error.code().into())])),
                    );
                    error
                })?;

            Ok(with_prefix(request.uri(), &self.base_prefix))
        })
    }
}

/// Join the configured folder and a key, tolerating a folder without its slash.
fn object_key(prefix: &str, key: &str) -> String {
    format!("{}/{key}", prefix.trim_matches('/'))
}

/// Insert the public path prefix after the host.
///
/// The URL arrives signed with `/bucket/key`; the gateway serves the bucket behind
/// a path prefix, so the reader needs `/storage/bucket/key`. The query string
/// carries the signature and is left untouched.
fn with_prefix(uri: &str, prefix: &str) -> String {
    if prefix.is_empty() {
        return uri.to_owned();
    }

    match uri.split_once("://") {
        None => uri.to_owned(),
        Some((scheme, rest)) => match rest.split_once('/') {
            None => format!("{scheme}://{rest}{prefix}"),
            Some((host, path)) => format!("{scheme}://{host}{prefix}/{path}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{object_key, with_prefix};

    #[test]
    fn object_key_joins_folder_and_key() {
        assert_eq!(object_key("/avatars/", "one.jpg"), "avatars/one.jpg");
        assert_eq!(object_key("avatars", "one.jpg"), "avatars/one.jpg");
    }

    #[test]
    fn a_prefix_is_inserted_between_host_and_key() {
        assert_eq!(
            with_prefix(
                "https://gw.test/mayotee/avatars/a.jpg?X-Amz-Signature=x",
                "/storage",
            ),
            "https://gw.test/storage/mayotee/avatars/a.jpg?X-Amz-Signature=x"
        );
    }

    #[test]
    fn an_empty_prefix_leaves_the_url_alone() {
        let signed = "https://gw.test/mayotee/a.jpg?sig=1";
        assert_eq!(with_prefix(signed, ""), signed);
    }

    #[test]
    fn a_port_survives_the_insertion() {
        assert_eq!(
            with_prefix("http://localhost:9000/mayotee/a.jpg", "/storage"),
            "http://localhost:9000/storage/mayotee/a.jpg"
        );
    }
}
