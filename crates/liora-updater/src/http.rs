use crate::{Updater, UpdaterError};
use std::{
    io::{self, Read},
    time::Duration,
};
use ureq::{Body, http::Response};

const TEXT_RESPONSE_LIMIT: u64 = 10 * 1024 * 1024;

impl Updater {
    pub(super) fn get(&self, url: &str) -> Result<Response<Body>, UpdaterError> {
        Ok(ureq::Agent::config_builder()
            // Preserve the old connect cap as well as the caller's overall deadline
            .timeout_connect(Some(Duration::from_secs(30)))
            .max_redirects(4)
            .proxy(None)
            .timeout_global(Some(self.timeout))
            .build()
            .new_agent()
            .get(url)
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", &self.user_agent)
            .call()?)
    }

    pub(super) fn get_text(&self, url: &str) -> Result<String, UpdaterError> {
        let mut bytes = Vec::new();
        // Preserve ureq 2's byte limit and lossy UTF-8 regardless of Content-Type
        self.get(url)?
            .into_body()
            .into_reader()
            .take(TEXT_RESPONSE_LIMIT + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > TEXT_RESPONSE_LIMIT {
            return Err(io::Error::other("response too big for into_string").into());
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
