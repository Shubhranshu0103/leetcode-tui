#[cfg(test)]
mod integration_tests {
    use crate::api::LeetCodeClient;
    use crate::config::Session;

    fn get_test_client() -> Option<LeetCodeClient> {
        // Try to load session from config - skip tests if not authenticated
        let session = Session {
            session_cookie: std::env::var("LEETCODE_SESSION").ok(),
            csrf_token: std::env::var("LEETCODE_CSRF_TOKEN").ok(),
        };

        if !session.is_authenticated() {
            // Try to load from file
            if let Ok(config_manager) = crate::config::ConfigManager::new() {
                if let Ok(file_session) = config_manager.load_session() {
                    if file_session.is_authenticated() {
                        return LeetCodeClient::new(file_session).ok();
                    }
                }
            }
            return None;
        }

        LeetCodeClient::new(session).ok()
    }

    #[tokio::test]
    async fn test_get_problem_list() {
        let Some(client) = get_test_client() else {
            eprintln!("Skipping test: no valid session credentials");
            return;
        };

        let problems = client.get_problem_list(10, 0).await;
        assert!(
            problems.is_ok(),
            "Failed to fetch problem list: {:?}",
            problems.err()
        );

        let problems = problems.unwrap();
        assert!(!problems.is_empty(), "Problem list should not be empty");

        let first = &problems[0];
        assert!(!first.frontend_id.is_empty());
        assert!(!first.title.is_empty());
        assert!(!first.title_slug.is_empty());
        // V2 API returns difficulty as "EASY", "MEDIUM", "HARD" (uppercase)
        assert!(
            ["Easy", "Medium", "Hard", "EASY", "MEDIUM", "HARD"]
                .contains(&first.difficulty.as_str()),
            "Unexpected difficulty value: {}",
            first.difficulty
        );
    }

    #[tokio::test]
    async fn test_get_problem_content() {
        let Some(client) = get_test_client() else {
            eprintln!("Skipping test: no valid session credentials");
            return;
        };

        let content = client.get_problem_content("two-sum").await;
        assert!(
            content.is_ok(),
            "Failed to fetch problem content: {:?}",
            content.err()
        );

        let content = content.unwrap();
        assert_eq!(content.title_slug, "two-sum");
        assert!(!content.title.is_empty());
        assert!(!content.content.is_empty());
        assert!(["Easy", "Medium", "Hard"].contains(&content.difficulty.as_str()));
    }

    #[tokio::test]
    async fn test_get_editor_data() {
        let Some(client) = get_test_client() else {
            eprintln!("Skipping test: no valid session credentials");
            return;
        };

        let editor_data = client.get_editor_data("two-sum").await;
        assert!(
            editor_data.is_ok(),
            "Failed to fetch editor data: {:?}",
            editor_data.err()
        );

        let editor_data = editor_data.unwrap();
        assert!(!editor_data.question_id.is_empty());
        assert!(!editor_data.code_snippets.is_empty());

        // Check for common language snippets
        let has_rust = editor_data.get_code_snippet("rust").is_some();
        let has_python = editor_data.get_code_snippet("python").is_some();
        let has_cpp = editor_data.get_code_snippet("cpp").is_some();

        assert!(
            has_rust || has_python || has_cpp,
            "Expected at least one common language snippet"
        );
    }
}
