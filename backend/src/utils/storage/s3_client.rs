//! S3-compatible object storage client (MinIO locally, Cloudflare R2 in production).

use aws_credential_types::Credentials;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{
    BehaviorVersion, Region, RequestChecksumCalculation, ResponseChecksumValidation,
};
use aws_sdk_s3::primitives::ByteStream;

use crate::config::Config;
use crate::errors::{AppError, AppResult};

const IMMUTABLE_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";

fn validate_object_key(key: &str) -> AppResult<()> {
    if key.is_empty()
        || key.starts_with('/')
        || key.contains("..")
        || key.chars().any(|c| c.is_control() || c == '\\')
    {
        return Err(AppError::Internal("invalid object storage key".to_string()));
    }
    Ok(())
}

/// Cloneable S3/R2 client configured from [`Config`].
#[derive(Clone, Debug)]
pub struct StorageClient {
    client: Client,
    bucket: String,
    endpoint: String,
    public_base_url: Option<String>,
}

impl StorageClient {
    /// Builds a [`StorageClient`] when all required `S3_*` settings are present.
    ///
    /// Uses `RequestChecksumCalculation::WhenRequired` and
    /// `ResponseChecksumValidation::WhenRequired` for full Cloudflare R2 compatibility.
    pub fn from_config(cfg: &Config) -> Option<Self> {
        if !cfg.is_storage_configured() {
            return None;
        }

        let creds = Credentials::new(
            cfg.s3_access_key_id.trim(),
            cfg.s3_secret_access_key.trim(),
            None,
            None,
            "env",
        );

        let region_name = if cfg.s3_region.trim().is_empty() {
            "auto"
        } else {
            cfg.s3_region.trim()
        };

        let endpoint = cfg.s3_endpoint.trim().trim_end_matches('/').to_string();
        let s3_config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .credentials_provider(creds)
            .region(Region::new(region_name.to_string()))
            .endpoint_url(endpoint.clone())
            .force_path_style(cfg.s3_force_path_style)
            .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
            .response_checksum_validation(ResponseChecksumValidation::WhenRequired)
            .build();

        let public_base_url = {
            let trimmed = cfg.s3_public_base_url.trim().trim_end_matches('/');
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        };

        Some(Self {
            client: Client::from_conf(s3_config),
            bucket: cfg.s3_bucket.trim().to_string(),
            endpoint,
            public_base_url,
        })
    }

    /// Returns the configured bucket name.
    pub fn bucket(&self) -> &str {
        &self.bucket
    }

    /// Computes the public URL for an uploaded object key.
    pub fn public_url(&self, key: &str) -> String {
        match &self.public_base_url {
            Some(base) => format!("{base}/{key}"),
            None => format!("{}/{}/{}", self.endpoint, self.bucket, key),
        }
    }

    /// Extracts the validated object key if `url` belongs to this storage client's
    /// configured public URL prefix. Returns `None` for external URLs.
    pub fn object_key_from_public_url<'a>(&self, url: &'a str) -> Option<&'a str> {
        let prefix = match &self.public_base_url {
            Some(base) => format!("{base}/"),
            None => format!("{}/{}/", self.endpoint, self.bucket),
        };
        let key = url.strip_prefix(&prefix)?;
        if key.is_empty()
            || key.contains('?')
            || key.contains('#')
            || validate_object_key(key).is_err()
        {
            return None;
        }
        Some(key)
    }

    /// Uploads verified bytes with canonical `Content-Type` and immutable caching,
    /// returning the public URL of the stored object.
    pub async fn put_object(
        &self,
        key: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> AppResult<String> {
        validate_object_key(key)?;
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .content_type(content_type)
            .cache_control(IMMUTABLE_CACHE_CONTROL)
            .body(ByteStream::from(bytes))
            .send()
            .await
            .map_err(|err| AppError::Internal(format!("object storage upload failed: {err}")))?;

        Ok(self.public_url(key))
    }

    /// Deletes an object by key from the configured bucket.
    pub async fn delete_object(&self, key: &str) -> AppResult<()> {
        validate_object_key(key)?;
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|err| AppError::Internal(format!("object storage delete failed: {err}")))?;

        Ok(())
    }

    /// Ensures the configured bucket exists (useful for local Docker/CI test bootstrapping).
    pub async fn ensure_bucket_exists(&self) -> AppResult<()> {
        if self
            .client
            .head_bucket()
            .bucket(&self.bucket)
            .send()
            .await
            .is_ok()
        {
            return Ok(());
        }

        self.client
            .create_bucket()
            .bucket(&self.bucket)
            .send()
            .await
            .map_err(|err| AppError::Internal(format!("bucket creation failed: {err}")))?;

        Ok(())
    }
}
