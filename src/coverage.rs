#[cfg(test)]
mod tests {
    const OPENAPI_COVERAGE: [(&str, &str, &str); 24] = [
        ("GET", "/health", "health"),
        ("GET", "/meta", "meta"),
        ("GET", "/users/me", "users me"),
        ("GET", "/spaces", "spaces list"),
        ("POST", "/spaces", "spaces create"),
        ("GET", "/spaces/{spaceId}/agents", "agents list"),
        ("POST", "/spaces/{spaceId}/agents", "agents create"),
        (
            "GET",
            "/spaces/{spaceId}/agents/{agentId}/drive/files",
            "drive list-files",
        ),
        (
            "PUT",
            "/spaces/{spaceId}/agents/{agentId}/drive/files",
            "drive upsert-file",
        ),
        (
            "POST",
            "/spaces/{spaceId}/agents/{agentId}/chat-sessions",
            "chat create",
        ),
        (
            "POST",
            "/spaces/{spaceId}/agents/{agentId}/embed-sessions",
            "embed create-session",
        ),
        (
            "POST",
            "/spaces/{spaceId}/agents/{agentId}/embed-urls",
            "embed create-url",
        ),
        (
            "POST",
            "/embed/chat-sessions/{sessionId}/messages",
            "embed post-message",
        ),
        (
            "GET",
            "/embed/chat-sessions/{sessionId}",
            "embed get-session",
        ),
        ("GET", "/agent-sessions", "agent-sessions list"),
        ("GET", "/agent-sessions/{id}", "agent-sessions get"),
        ("GET", "/system-admin/stats", "system-admin stats"),
        ("GET", "/system-admin/users", "system-admin users"),
        ("GET", "/system-admin/spaces", "system-admin spaces"),
        ("GET", "/system-admin/artifacts", "system-admin artifacts"),
        (
            "GET",
            "/system-admin/notifications",
            "system-admin notifications",
        ),
        ("GET", "/system-admin/posts", "system-admin posts"),
        (
            "GET",
            "/system-admin/crm/contacts",
            "system-admin crm list-contacts",
        ),
        (
            "POST",
            "/system-admin/crm/contacts/import",
            "system-admin crm import-contacts",
        ),
    ];

    #[test]
    fn documents_current_buda_openapi_coverage() {
        assert_eq!(OPENAPI_COVERAGE.len(), 24);
        assert!(OPENAPI_COVERAGE
            .iter()
            .any(|route| route == &("POST", "/spaces", "spaces create")));
        assert!(OPENAPI_COVERAGE.iter().any(|route| route
            == &(
                "PUT",
                "/spaces/{spaceId}/agents/{agentId}/drive/files",
                "drive upsert-file"
            )));
        assert!(OPENAPI_COVERAGE.iter().any(|route| route
            == &(
                "POST",
                "/system-admin/crm/contacts/import",
                "system-admin crm import-contacts"
            )));
    }
}
