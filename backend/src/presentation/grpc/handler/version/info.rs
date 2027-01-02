use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{domain::models::AppInfo, presentation::Dependencies};

pub(crate) struct VersionHandler {
    app_info: AppInfo,
}

impl VersionHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            app_info: dependencies.app_info,
        }
    }
}

#[tonic::async_trait]
impl proto::version_service_server::VersionService for VersionHandler {
    async fn get(
        &self,
        _request: Request<proto::VersionServiceGetRequest>,
    ) -> Result<Response<proto::VersionServiceGetResponse>, Status> {
        Ok(Response::new(proto::VersionServiceGetResponse {
            name: self.app_info.name.to_owned(),
            version: self.app_info.version.to_owned(),
        }))
    }
}
