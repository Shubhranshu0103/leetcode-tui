#![allow(dead_code)]

use anyhow::{Context, Result};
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

    fn build_request(
        &self,
        query: &str,
        variables: serde_json::Value,
    ) -> Result<reqwest::RequestBuilder> {
        let body = serde_json::json!({
            "query": query,
            "variables": variables,
        });

        let mut request = self
            .client
            .post(LEETCODE_GRAPHQL_URL)
            .header("Content-Type", "application/json")
            .header("Referer", LEETCODE_BASE_URL)
            .json(&body);

        if let Some(csrf_token) = &self.session.csrf_token {
            request = request.header("X-CSRFToken", csrf_token);
        }

        if let Some(session_cookie) = &self.session.session_cookie {
            request = request.header("Cookie", format!("LEETCODE_SESSION={}", session_cookie));
        }

        Ok(request)
    }

    /// Fetch the list of problems using V2 API
    pub async fn get_problem_list(&self, limit: i32, skip: i32) -> Result<Vec<Problem>> {
        let query = r#"
            query problemsetQuestionListV2($limit: Int, $skip: Int, $categorySlug: String) {
                problemsetQuestionListV2(limit: $limit, skip: $skip, categorySlug: $categorySlug) {
                    questions {
                        id
                        questionFrontendId
                        title
                        titleSlug
                        difficulty
                        paidOnly
                        acRate
                    }
                }
            }
        "#;

        let variables = serde_json::json!({
            "limit": limit,
            "skip": skip,
            "categorySlug": "all-code-essentials",
        });

        let response = self
            .build_request(query, variables)?
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("Failed to read response body")?;

        if !status.is_success() {
            anyhow::bail!("API returned error status {}: {}", status, text);
        }

        let data: GraphQLResponse<ProblemSetQuestionListV2Data> =
            serde_json::from_str(&text).context("Failed to parse response")?;

        if let Some(errors) = data.errors {
            anyhow::bail!("GraphQL errors: {:?}", errors);
        }

        let questions = data
            .data
            .ok_or_else(|| anyhow::anyhow!("No data in response"))?
            .problemset_question_list_v2
            .questions;

        Ok(questions)
    }

    /// Fetch problem content (description)
    pub async fn get_problem_content(&self, title_slug: &str) -> Result<ProblemContent> {
        let query = r#"
            query questionContent($titleSlug: String!) {
                question(titleSlug: $titleSlug) {
                    questionId
                    title
                    titleSlug
                    content
                    difficulty
                    exampleTestcases
                    categoryTitle
                }
            }
        "#;

        let variables = serde_json::json!({
            "titleSlug": title_slug,
        });

        let response = self
            .build_request(query, variables)?
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("Failed to read response body")?;

        if !status.is_success() {
            anyhow::bail!("API returned error status {}: {}", status, text);
        }

        let data: GraphQLResponse<QuestionContentData> =
            serde_json::from_str(&text).context("Failed to parse response")?;

        if let Some(errors) = data.errors {
            anyhow::bail!("GraphQL errors: {:?}", errors);
        }

        let content = data
            .data
            .ok_or_else(|| anyhow::anyhow!("No data in response"))?
            .question;

        Ok(content)
    }

    /// Fetch editor data (code stubs)
    pub async fn get_editor_data(&self, title_slug: &str) -> Result<EditorData> {
        let query = r#"
            query questionEditorData($titleSlug: String!) {
                question(titleSlug: $titleSlug) {
                    questionId
                    questionFrontendId
                    codeSnippets {
                        lang
                        langSlug
                        code
                    }
                    envInfo
                    enableRunCode
                }
            }
        "#;

        let variables = serde_json::json!({
            "titleSlug": title_slug,
        });

        let response = self
            .build_request(query, variables)?
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("Failed to read response body")?;

        if !status.is_success() {
            anyhow::bail!("API returned error status {}: {}", status, text);
        }

        let data: GraphQLResponse<QuestionEditorDataData> =
            serde_json::from_str(&text).context("Failed to parse response")?;

        if let Some(errors) = data.errors {
            anyhow::bail!("GraphQL errors: {:?}", errors);
        }

        let editor_data = data
            .data
            .ok_or_else(|| anyhow::anyhow!("No data in response"))?
            .question;

        Ok(editor_data)
    }

    /// Submit code for a problem
    pub async fn submit_code(
        &self,
        title_slug: &str,
        language: &str,
        code: &str,
    ) -> Result<SubmissionResult> {
        let query = r#"
            mutation submitCode($titleSlug: String!, $language: String!, $code: String!) {
                submitCode(titleSlug: $titleSlug, language: $language, code: $code) {
                    submissionId
                }
            }
        "#;

        let variables = serde_json::json!({
            "titleSlug": title_slug,
            "language": language,
            "code": code,
        });

        let response = self
            .build_request(query, variables)?
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("Failed to read response body")?;

        if !status.is_success() {
            anyhow::bail!("API returned error status {}: {}", status, text);
        }

        let data: GraphQLResponse<SubmitCodeData> =
            serde_json::from_str(&text).context("Failed to parse response")?;

        if let Some(errors) = data.errors {
            anyhow::bail!("GraphQL errors: {:?}", errors);
        }

        let submission = data
            .data
            .ok_or_else(|| anyhow::anyhow!("No data in response"))?
            .submit_code;

        Ok(submission)
    }

    /// Fetch submission details
    pub async fn get_submission_details(&self, submission_id: i64) -> Result<SubmissionDetails> {
        let query = r#"
            query submissionDetails($submissionId: Int!) {
                submissionDetails(submissionId: $submissionId) {
                    runtime
                    runtimeDisplay
                    runtimePercentile
                    memory
                    memoryDisplay
                    memoryPercentile
                    code
                    timestamp
                    statusCode
                    user {
                        username
                    }
                    lang {
                        name
                        verboseName
                    }
                    question {
                        questionId
                    }
                    notes
                    flagType
                    topicTags {
                        tagId
                        slug
                        name
                    }
                    runtimeError
                    compileError
                    lastTestcase
                }
            }
        "#;

        let variables = serde_json::json!({
            "submissionId": submission_id,
        });

        let response = self
            .build_request(query, variables)?
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("Failed to read response body")?;

        if !status.is_success() {
            anyhow::bail!("API returned error status {}: {}", status, text);
        }

        let data: GraphQLResponse<SubmissionDetailsData> =
            serde_json::from_str(&text).context("Failed to parse response")?;

        if let Some(errors) = data.errors {
            anyhow::bail!("GraphQL errors: {:?}", errors);
        }

        let details = data
            .data
            .ok_or_else(|| anyhow::anyhow!("No data in response"))?
            .submission_details;

        Ok(details)
    }

    /// Fetch user's solved problems
    pub async fn get_user_profile_questions(&self, username: &str) -> Result<UserProfileQuestions> {
        let query = r#"
            query userProfileQuestions($username: String!) {
                userProfileQuestions(username: $username) {
                    totalNum
                    questions {
                        questionId
                        questionFrontendId
                        questionTitle
                        questionTitleSlug
                        difficulty
                        status
                    }
                }
            }
        "#;

        let variables = serde_json::json!({
            "username": username,
        });

        let response = self
            .build_request(query, variables)?
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("Failed to read response body")?;

        if !status.is_success() {
            anyhow::bail!("API returned error status {}: {}", status, text);
        }

        let data: GraphQLResponse<UserProfileQuestionsData> =
            serde_json::from_str(&text).context("Failed to parse response")?;

        if let Some(errors) = data.errors {
            anyhow::bail!("GraphQL errors: {:?}", errors);
        }

        let profile = data
            .data
            .ok_or_else(|| anyhow::anyhow!("No data in response"))?
            .user_profile_questions;

        Ok(profile)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Problem {
    #[serde(rename = "questionFrontendId")]
    pub frontend_id: String,
    pub title: String,
    #[serde(rename = "titleSlug")]
    pub title_slug: String,
    pub difficulty: String,
    #[serde(rename = "paidOnly")]
    pub is_paid_only: bool,
    #[serde(rename = "acRate")]
    pub ac_rate: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProblemContent {
    #[serde(rename = "questionId")]
    pub question_id: String,
    pub title: String,
    #[serde(rename = "titleSlug")]
    pub title_slug: String,
    pub content: String,
    pub difficulty: String,
    #[serde(rename = "exampleTestcases")]
    pub example_testcases: Option<String>,
    #[serde(rename = "categoryTitle")]
    pub category_title: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CodeSnippet {
    pub lang: String,
    #[serde(rename = "langSlug")]
    pub lang_slug: String,
    pub code: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EditorData {
    #[serde(rename = "questionId")]
    pub question_id: String,
    #[serde(rename = "questionFrontendId")]
    pub question_frontend_id: String,
    #[serde(rename = "codeSnippets")]
    pub code_snippets: Vec<CodeSnippet>,
    #[serde(rename = "envInfo")]
    pub env_info: Option<String>,
    #[serde(rename = "enableRunCode")]
    pub enable_run_code: bool,
}

impl EditorData {
    pub fn get_code_snippet(&self, lang: &str) -> Option<&str> {
        self.code_snippets
            .iter()
            .find(|s| s.lang_slug == lang)
            .map(|s| s.code.as_str())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SubmissionResult {
    #[serde(rename = "submissionId")]
    pub submission_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SubmissionDetails {
    pub runtime: Option<i32>,
    #[serde(rename = "runtimeDisplay")]
    pub runtime_display: Option<String>,
    #[serde(rename = "runtimePercentile")]
    pub runtime_percentile: Option<f64>,
    pub memory: Option<f64>,
    #[serde(rename = "memoryDisplay")]
    pub memory_display: Option<String>,
    #[serde(rename = "memoryPercentile")]
    pub memory_percentile: Option<f64>,
    pub code: String,
    pub timestamp: i64,
    #[serde(rename = "statusCode")]
    pub status_code: String,
    pub user: User,
    pub lang: Language,
    pub question: QuestionRef,
    pub notes: Option<String>,
    #[serde(rename = "flagType")]
    pub flag_type: String,
    #[serde(rename = "topicTags")]
    pub topic_tags: Vec<TopicTag>,
    #[serde(rename = "runtimeError")]
    pub runtime_error: Option<String>,
    #[serde(rename = "compileError")]
    pub compile_error: Option<String>,
    #[serde(rename = "lastTestcase")]
    pub last_testcase: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct User {
    pub username: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Language {
    pub name: String,
    #[serde(rename = "verboseName")]
    pub verbose_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QuestionRef {
    #[serde(rename = "questionId")]
    pub question_id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TopicTag {
    #[serde(rename = "tagId")]
    pub tag_id: i64,
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserQuestion {
    #[serde(rename = "questionId")]
    pub question_id: String,
    #[serde(rename = "questionFrontendId")]
    pub question_frontend_id: String,
    #[serde(rename = "questionTitle")]
    pub question_title: String,
    #[serde(rename = "questionTitleSlug")]
    pub question_title_slug: String,
    pub difficulty: String,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserProfileQuestions {
    #[serde(rename = "totalNum")]
    pub total_num: i32,
    pub questions: Vec<UserQuestion>,
}

// GraphQL response wrappers

#[derive(Debug, Clone, Deserialize)]
struct GraphQLResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphQLError>>,
}

#[derive(Debug, Clone, Deserialize)]
struct GraphQLError {
    message: String,
}

#[derive(Debug, Clone, Deserialize)]
struct ProblemSetQuestionListV2Data {
    #[serde(rename = "problemsetQuestionListV2")]
    problemset_question_list_v2: ProblemSetQuestionListV2,
}

#[derive(Debug, Clone, Deserialize)]
struct ProblemSetQuestionListV2 {
    questions: Vec<Problem>,
}

#[derive(Debug, Clone, Deserialize)]
struct QuestionContentData {
    question: ProblemContent,
}

#[derive(Debug, Clone, Deserialize)]
struct QuestionEditorDataData {
    question: EditorData,
}

#[derive(Debug, Clone, Deserialize)]
struct SubmitCodeData {
    #[serde(rename = "submitCode")]
    submit_code: SubmissionResult,
}

#[derive(Debug, Clone, Deserialize)]
struct SubmissionDetailsData {
    #[serde(rename = "submissionDetails")]
    submission_details: SubmissionDetails,
}

#[derive(Debug, Clone, Deserialize)]
struct UserProfileQuestionsData {
    #[serde(rename = "userProfileQuestions")]
    user_profile_questions: UserProfileQuestions,
}

#[cfg(test)]
mod tests;
