use chrono::{DateTime, Utc};
use mayotee_proto::{
    google::protobuf::Timestamp,
    mayotee::v1::{AuditFields, PageRequest, PageResponse},
};

use crate::domain::usecases::Page;

const DEFAULT_LIMIT: u32 = 10;
const MAX_LIMIT: u32 = 100;

pub(crate) fn page(request: Option<&PageRequest>) -> Page {
    let limit = request.map(|value| value.limit).unwrap_or(0);
    let offset = request.map(|value| value.offset).unwrap_or(0);
    Page {
        limit: if limit == 0 {
            DEFAULT_LIMIT
        } else {
            limit.min(MAX_LIMIT)
        },
        offset,
    }
}

pub(crate) fn page_response(page: Page, total: u64) -> PageResponse {
    PageResponse {
        limit: page.limit,
        offset: page.offset,
        total,
    }
}

pub(crate) fn timestamp(value: DateTime<Utc>) -> Timestamp {
    Timestamp {
        seconds: value.timestamp(),
        nanos: value.timestamp_subsec_nanos() as i32,
    }
}

pub(crate) fn optional_timestamp(value: Option<DateTime<Utc>>) -> Option<Timestamp> {
    value.map(timestamp)
}

pub(crate) fn parse_timestamp(value: Option<&Timestamp>) -> Result<Option<DateTime<Utc>>, ()> {
    let Some(value) = value else {
        return Ok(None);
    };
    let nanos = u32::try_from(value.nanos).map_err(|_| ())?;
    DateTime::from_timestamp(value.seconds, nanos)
        .map(Some)
        .ok_or(())
}

pub(crate) fn audit(
    created_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
) -> Option<AuditFields> {
    Some(AuditFields {
        created_at: Some(timestamp(created_at)),
        updated_at: optional_timestamp(updated_at),
    })
}
