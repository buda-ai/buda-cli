use std::fs;

use anyhow::{anyhow, Context, Result};
use reqwest::Method;
use serde_json::{json, Value};

use crate::cli::*;
use crate::client::{json_body, optional_query, push_query, BudaClient};

pub(crate) async fn dispatch(client: &BudaClient, command: Commands) -> Result<Value> {
    match command {
        Commands::Health => client.public(Method::GET, "/health", None, None).await,
        Commands::Meta => client.public(Method::GET, "/meta", None, None).await,
        Commands::Users(command) => match command.command {
            UsersSubcommand::Me => client.user(Method::GET, "/users/me", None, None).await,
        },
        Commands::Spaces(command) => match command.command {
            SpacesSubcommand::List => client.user(Method::GET, "/spaces", None, None).await,
            SpacesSubcommand::Create(args) => {
                client
                    .user(
                        Method::POST,
                        "/spaces",
                        None,
                        Some(json_body([
                            ("name", Some(json!(args.name))),
                            ("slug", args.slug.map(Value::String)),
                            ("logo", args.logo.map(Value::String)),
                        ])),
                    )
                    .await
            }
        },
        Commands::Agents(command) => match command.command {
            AgentsSubcommand::List(args) => {
                client
                    .user(
                        Method::GET,
                        &format!("/spaces/{}/agents", args.space_id),
                        None,
                        None,
                    )
                    .await
            }
            AgentsSubcommand::Create(args) => {
                client
                    .user(
                        Method::POST,
                        &format!("/spaces/{}/agents", args.space_id),
                        None,
                        Some(json_body([
                            ("name", Some(json!(args.name))),
                            ("emoji", args.emoji.map(Value::String)),
                            ("instructions", args.instructions.map(Value::String)),
                            (
                                "storageType",
                                args.storage_type.map(|value| json!(value.as_api_value())),
                            ),
                        ])),
                    )
                    .await
            }
        },
        Commands::Drive(command) => match command.command {
            DriveSubcommand::ListFiles(args) => {
                let query = optional_query([("path", args.path)]);
                client
                    .user(
                        Method::GET,
                        &format!(
                            "/spaces/{}/agents/{}/drive/files",
                            args.space_id, args.agent_id
                        ),
                        Some(query),
                        None,
                    )
                    .await
            }
            DriveSubcommand::UpsertFile(args) => {
                let content = match (args.content, args.content_file) {
                    (Some(content), None) => content,
                    (None, Some(path)) => fs::read_to_string(&path)
                        .with_context(|| format!("failed to read content file: {path}"))?,
                    (None, None) => return Err(anyhow!("provide --content or --content-file")),
                    (Some(_), Some(_)) => unreachable!("clap enforces conflicts_with"),
                };
                client
                    .user(
                        Method::PUT,
                        &format!(
                            "/spaces/{}/agents/{}/drive/files",
                            args.space_id, args.agent_id
                        ),
                        None,
                        Some(json_body([
                            ("path", Some(json!(args.path))),
                            ("content", Some(json!(content))),
                            ("mimeType", args.mime_type.map(Value::String)),
                        ])),
                    )
                    .await
            }
        },
        Commands::Chat(command) => match command.command {
            ChatSubcommand::Create(args) => {
                client
                    .user(
                        Method::POST,
                        &format!(
                            "/spaces/{}/agents/{}/chat-sessions",
                            args.space_id, args.agent_id
                        ),
                        None,
                        Some(json_body([
                            ("message", Some(json!(args.message))),
                            ("title", args.title.map(Value::String)),
                            ("sessionId", args.session_id.map(Value::String)),
                            ("mode", args.mode.map(|value| json!(value.as_api_value()))),
                            ("model", args.model.map(Value::String)),
                            ("startRun", args.start_run.map(Value::Bool)),
                        ])),
                    )
                    .await
            }
        },
        Commands::Embed(command) => match command.command {
            EmbedSubcommand::CreateSession(args) => {
                client
                    .user(
                        Method::POST,
                        &format!(
                            "/spaces/{}/agents/{}/embed-sessions",
                            args.space_id, args.agent_id
                        ),
                        None,
                        Some(embed_session_body(args)?),
                    )
                    .await
            }
            EmbedSubcommand::CreateUrl(args) => {
                client
                    .user(
                        Method::POST,
                        &format!(
                            "/spaces/{}/agents/{}/embed-urls",
                            args.space_id, args.agent_id
                        ),
                        None,
                        Some(embed_session_body(args)?),
                    )
                    .await
            }
            EmbedSubcommand::PostMessage(args) => {
                client
                    .embed(
                        Method::POST,
                        &format!("/embed/chat-sessions/{}/messages", args.session_id),
                        None,
                        Some(json_body([
                            ("message", Some(json!(args.message))),
                            ("mode", args.mode.map(|value| json!(value.as_api_value()))),
                            ("startRun", args.start_run.map(Value::Bool)),
                        ])),
                    )
                    .await
            }
            EmbedSubcommand::GetSession(args) => {
                client
                    .embed(
                        Method::GET,
                        &format!("/embed/chat-sessions/{}", args.session_id),
                        None,
                        None,
                    )
                    .await
            }
        },
        Commands::AgentSessions(command) => match command.command {
            AgentSessionsSubcommand::List(args) => {
                let query = optional_query([
                    ("limit", args.limit.map(|value| value.to_string())),
                    ("offset", args.offset.map(|value| value.to_string())),
                    (
                        "status",
                        args.status.map(|value| value.as_api_value().to_string()),
                    ),
                ]);
                client
                    .user(Method::GET, "/agent-sessions", Some(query), None)
                    .await
            }
            AgentSessionsSubcommand::Get(args) => {
                client
                    .user(
                        Method::GET,
                        &format!("/agent-sessions/{}", args.id),
                        None,
                        None,
                    )
                    .await
            }
        },
        Commands::SystemAdmin(command) => match command.command {
            SystemAdminSubcommand::Stats => {
                client
                    .system_admin(Method::GET, "/system-admin/stats", None, None)
                    .await
            }
            SystemAdminSubcommand::Users(args) => {
                client
                    .system_admin(
                        Method::GET,
                        "/system-admin/users",
                        Some(search_page_query(args.page)),
                        None,
                    )
                    .await
            }
            SystemAdminSubcommand::Spaces(args) => {
                client
                    .system_admin(
                        Method::GET,
                        "/system-admin/spaces",
                        Some(search_page_query(args.page)),
                        None,
                    )
                    .await
            }
            SystemAdminSubcommand::Artifacts(args) => {
                let mut query = search_page_query(args.page);
                push_query(&mut query, "type", args.r#type);
                push_query(&mut query, "taskId", args.task_id);
                client
                    .system_admin(Method::GET, "/system-admin/artifacts", Some(query), None)
                    .await
            }
            SystemAdminSubcommand::Notifications(args) => {
                let mut query = search_page_query(args.page);
                push_query(&mut query, "userId", args.user_id);
                push_query(
                    &mut query,
                    "emailSent",
                    args.email_sent.map(|value| value.to_string()),
                );
                push_query(&mut query, "startDate", args.start_date);
                push_query(&mut query, "endDate", args.end_date);
                client
                    .system_admin(
                        Method::GET,
                        "/system-admin/notifications",
                        Some(query),
                        None,
                    )
                    .await
            }
            SystemAdminSubcommand::Posts(args) => {
                let mut query = search_page_query(args.page);
                push_query(&mut query, "spaceId", args.space_id);
                push_query(
                    &mut query,
                    "publishedOnly",
                    args.published_only.map(|value| value.to_string()),
                );
                client
                    .system_admin(Method::GET, "/system-admin/posts", Some(query), None)
                    .await
            }
            SystemAdminSubcommand::Crm(command) => match command.command {
                CrmSubcommand::ListContacts(args) => {
                    let mut query = search_page_query(args.page);
                    push_query(&mut query, "stage", args.stage);
                    push_query(&mut query, "source", args.source);
                    client
                        .system_admin(Method::GET, "/system-admin/crm/contacts", Some(query), None)
                        .await
                }
                CrmSubcommand::ImportContacts(args) => {
                    let contacts: Value = serde_json::from_str(&args.contacts_json)
                        .context("--contacts-json must be a JSON array")?;
                    if !contacts.is_array() {
                        return Err(anyhow!("--contacts-json must be a JSON array"));
                    }
                    client
                        .system_admin(
                            Method::POST,
                            "/system-admin/crm/contacts/import",
                            None,
                            Some(json_body([
                                ("contacts", Some(contacts)),
                                (
                                    "source",
                                    args.source.map(|value| json!(value.as_api_value())),
                                ),
                                (
                                    "applyTagIds",
                                    if args.apply_tag_id.is_empty() {
                                        None
                                    } else {
                                        Some(json!(args.apply_tag_id))
                                    },
                                ),
                            ])),
                        )
                        .await
                }
            },
        },
    }
}

fn embed_session_body(args: CreateEmbedSessionArgs) -> Result<Value> {
    let metadata = match args.metadata_json {
        Some(value) => Some(
            serde_json::from_str::<Value>(&value)
                .context("--metadata-json must be a valid JSON object")?,
        ),
        None => None,
    };
    if metadata.as_ref().is_some_and(|value| !value.is_object()) {
        return Err(anyhow!("--metadata-json must be a JSON object"));
    }

    Ok(json_body([
        ("externalUserId", Some(json!(args.external_user_id))),
        ("displayName", args.display_name.map(Value::String)),
        ("sessionId", args.session_id.map(Value::String)),
        ("ttlSeconds", args.ttl_seconds.map(|value| json!(value))),
        ("mode", args.mode.map(|value| json!(value.as_api_value()))),
        ("metadata", metadata),
    ]))
}

fn search_page_query(args: SearchPageArgs) -> Vec<(&'static str, String)> {
    optional_query([
        ("search", args.search),
        ("limit", args.limit.map(|value| value.to_string())),
        ("offset", args.offset.map(|value| value.to_string())),
    ])
}
