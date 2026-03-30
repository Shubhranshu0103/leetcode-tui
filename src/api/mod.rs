#![allow(dead_code)]

use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;

use crate::config::Session;

const LEETCODE_GRAPHQL_URL: &str = "https://leetcode.com/graphql";
const LEETCODE_BASE_URL: &str = "https://leetcode.com";

pub struct LeetCodeClient {
    client: Client,
    session: Session,
}

impl LeetCodeClient {
    pub fn new(session: Session) -> Result<Self> {
        let client = Client::builder().cookie_store(true).build()?;
        Ok(Self { client, session })
    }

    pub fn is_authenticated(&self) -> bool {
        self.session.is_authenticated()
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Problem {
    pub frontend_id: i32,
    pub title: String,
    pub title_slug: String,
    pub difficulty: String,
    pub is_paid_only: bool,
}
