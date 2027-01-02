use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::profile::avatar::{ManageAvatar, UploadAvatar},
    presentation::{
        Dependencies,
        grpc::{
            handler::profile::avatar_err::{remove_avatar_error, upload_avatar_error},
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct AvatarHandler {
    manage_avatar: Arc<dyn ManageAvatar>,
}

impl AvatarHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_avatar: Arc::clone(&dependencies.manage_avatar),
        }
    }
}

#[tonic::async_trait]
impl proto::profile_avatar_service_server::ProfileAvatarService for AvatarHandler {
    async fn upload(
        &self,
        request: Request<proto::ProfileAvatarServiceUploadRequest>,
    ) -> Result<Response<proto::ProfileAvatarServiceUploadResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let result = self
            .manage_avatar
            .upload_avatar(
                &context,
                UploadAvatar {
                    content: request.content,
                    content_type: request.content_type,
                },
            )
            .await
            .map_err(upload_avatar_error)?;
        Ok(Response::new(proto::ProfileAvatarServiceUploadResponse {
            url: result.url,
        }))
    }

    async fn remove(
        &self,
        request: Request<proto::ProfileAvatarServiceRemoveRequest>,
    ) -> Result<Response<proto::ProfileAvatarServiceRemoveResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        self.manage_avatar
            .remove_avatar(&context)
            .await
            .map_err(remove_avatar_error)?;
        Ok(Response::new(proto::ProfileAvatarServiceRemoveResponse {}))
    }
}
