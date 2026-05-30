use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "buda", about = "CLI for the Buda /api/v1 OpenAPI API")]
pub(crate) struct Cli {
    #[arg(
        long,
        env = "BUDA_API_BASE_URL",
        default_value = "https://buda.im/api/v1"
    )]
    pub(crate) base_url: String,

    #[arg(long, env = "BUDA_API_KEY", global = true)]
    pub(crate) api_key: Option<String>,

    #[arg(long, env = "BUDA_SYSTEM_ADMIN_KEY", global = true)]
    pub(crate) system_admin_key: Option<String>,

    #[arg(long, env = "BUDA_EMBED_TOKEN", global = true)]
    pub(crate) embed_token: Option<String>,

    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Commands {
    Health,
    Meta,
    Users(UsersCommand),
    Spaces(SpacesCommand),
    Agents(AgentsCommand),
    Drive(DriveCommand),
    Chat(ChatCommand),
    Embed(EmbedCommand),
    AgentSessions(AgentSessionsCommand),
    SystemAdmin(SystemAdminCommand),
}

#[derive(Args, Debug)]
pub(crate) struct UsersCommand {
    #[command(subcommand)]
    pub(crate) command: UsersSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum UsersSubcommand {
    Me,
}

#[derive(Args, Debug)]
pub(crate) struct SpacesCommand {
    #[command(subcommand)]
    pub(crate) command: SpacesSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum SpacesSubcommand {
    List,
    Create(CreateSpaceArgs),
}

#[derive(Args, Debug)]
pub(crate) struct CreateSpaceArgs {
    #[arg(long)]
    pub(crate) name: String,
    #[arg(long)]
    pub(crate) slug: Option<String>,
    #[arg(long)]
    pub(crate) logo: Option<String>,
}

#[derive(Args, Debug)]
pub(crate) struct AgentsCommand {
    #[command(subcommand)]
    pub(crate) command: AgentsSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum AgentsSubcommand {
    List(SpaceArgs),
    Create(CreateAgentArgs),
}

#[derive(Args, Debug)]
pub(crate) struct SpaceArgs {
    #[arg(long)]
    pub(crate) space_id: String,
}

#[derive(Args, Debug)]
pub(crate) struct AgentPathArgs {
    #[arg(long)]
    pub(crate) space_id: String,
    #[arg(long)]
    pub(crate) agent_id: String,
}

#[derive(Args, Debug)]
pub(crate) struct CreateAgentArgs {
    #[arg(long)]
    pub(crate) space_id: String,
    #[arg(long)]
    pub(crate) name: String,
    #[arg(long)]
    pub(crate) emoji: Option<String>,
    #[arg(long)]
    pub(crate) instructions: Option<String>,
    #[arg(long)]
    pub(crate) storage_type: Option<StorageType>,
}

#[derive(Clone, Debug, ValueEnum)]
pub(crate) enum StorageType {
    S3,
    Ebs,
}

impl StorageType {
    pub(crate) fn as_api_value(&self) -> &'static str {
        match self {
            Self::S3 => "s3",
            Self::Ebs => "ebs",
        }
    }
}

#[derive(Args, Debug)]
pub(crate) struct DriveCommand {
    #[command(subcommand)]
    pub(crate) command: DriveSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum DriveSubcommand {
    ListFiles(ListDriveFilesArgs),
    UpsertFile(UpsertDriveFileArgs),
}

#[derive(Args, Debug)]
pub(crate) struct ListDriveFilesArgs {
    #[arg(long)]
    pub(crate) space_id: String,
    #[arg(long)]
    pub(crate) agent_id: String,
    #[arg(long)]
    pub(crate) path: Option<String>,
}

#[derive(Args, Debug)]
pub(crate) struct UpsertDriveFileArgs {
    #[arg(long)]
    pub(crate) space_id: String,
    #[arg(long)]
    pub(crate) agent_id: String,
    #[arg(long)]
    pub(crate) path: String,
    #[arg(long, conflicts_with = "content_file")]
    pub(crate) content: Option<String>,
    #[arg(long, conflicts_with = "content")]
    pub(crate) content_file: Option<String>,
    #[arg(long)]
    pub(crate) mime_type: Option<String>,
}

#[derive(Args, Debug)]
pub(crate) struct ChatCommand {
    #[command(subcommand)]
    pub(crate) command: ChatSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum ChatSubcommand {
    Create(CreateChatSessionArgs),
}

#[derive(Args, Debug)]
pub(crate) struct CreateChatSessionArgs {
    #[arg(long)]
    pub(crate) space_id: String,
    #[arg(long)]
    pub(crate) agent_id: String,
    #[arg(long)]
    pub(crate) message: String,
    #[arg(long)]
    pub(crate) title: Option<String>,
    #[arg(long)]
    pub(crate) session_id: Option<String>,
    #[arg(long)]
    pub(crate) mode: Option<PromptMode>,
    #[arg(long)]
    pub(crate) model: Option<String>,
    #[arg(long)]
    pub(crate) start_run: Option<bool>,
}

#[derive(Clone, Debug, ValueEnum)]
pub(crate) enum PromptMode {
    Agent,
    Chat,
    Thinking,
    BuildApp,
}

impl PromptMode {
    pub(crate) fn as_api_value(&self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::Chat => "chat",
            Self::Thinking => "thinking",
            Self::BuildApp => "build-app",
        }
    }
}

#[derive(Args, Debug)]
pub(crate) struct EmbedCommand {
    #[command(subcommand)]
    pub(crate) command: EmbedSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum EmbedSubcommand {
    CreateSession(CreateEmbedSessionArgs),
    CreateUrl(CreateEmbedSessionArgs),
    PostMessage(PostEmbedMessageArgs),
    GetSession(EmbedSessionPathArgs),
}

#[derive(Args, Debug)]
pub(crate) struct CreateEmbedSessionArgs {
    #[arg(long)]
    pub(crate) space_id: String,
    #[arg(long)]
    pub(crate) agent_id: String,
    #[arg(long)]
    pub(crate) external_user_id: String,
    #[arg(long)]
    pub(crate) display_name: Option<String>,
    #[arg(long)]
    pub(crate) session_id: Option<String>,
    #[arg(long)]
    pub(crate) ttl_seconds: Option<u32>,
    #[arg(long)]
    pub(crate) mode: Option<PromptMode>,
    #[arg(long)]
    pub(crate) metadata_json: Option<String>,
}

#[derive(Args, Debug)]
pub(crate) struct PostEmbedMessageArgs {
    #[arg(long)]
    pub(crate) session_id: String,
    #[arg(long)]
    pub(crate) message: String,
    #[arg(long)]
    pub(crate) mode: Option<PromptMode>,
    #[arg(long)]
    pub(crate) start_run: Option<bool>,
}

#[derive(Args, Debug)]
pub(crate) struct EmbedSessionPathArgs {
    #[arg(long)]
    pub(crate) session_id: String,
}

#[derive(Args, Debug)]
pub(crate) struct AgentSessionsCommand {
    #[command(subcommand)]
    pub(crate) command: AgentSessionsSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum AgentSessionsSubcommand {
    List(ListAgentSessionsArgs),
    Get(GetAgentSessionArgs),
}

#[derive(Args, Debug)]
pub(crate) struct ListAgentSessionsArgs {
    #[arg(long)]
    pub(crate) limit: Option<u32>,
    #[arg(long)]
    pub(crate) offset: Option<u32>,
    #[arg(long)]
    pub(crate) status: Option<AgentSessionStatus>,
}

#[derive(Args, Debug)]
pub(crate) struct GetAgentSessionArgs {
    #[arg(long)]
    pub(crate) id: String,
}

#[derive(Clone, Debug, ValueEnum)]
pub(crate) enum AgentSessionStatus {
    Pending,
    InProgress,
    WaitingForInput,
    Completed,
    Failed,
    Cancelled,
}

impl AgentSessionStatus {
    pub(crate) fn as_api_value(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::WaitingForInput => "waiting_for_input",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Args, Debug)]
pub(crate) struct SystemAdminCommand {
    #[command(subcommand)]
    pub(crate) command: SystemAdminSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum SystemAdminSubcommand {
    Stats,
    Users(AdminListUsersArgs),
    Spaces(AdminListSpacesArgs),
    Artifacts(AdminListArtifactsArgs),
    Notifications(AdminListNotificationsArgs),
    Posts(AdminListPostsArgs),
    Crm(CrmCommand),
}

#[derive(Args, Debug)]
pub(crate) struct AdminListUsersArgs {
    #[command(flatten)]
    pub(crate) page: SearchPageArgs,
}

#[derive(Args, Debug)]
pub(crate) struct AdminListSpacesArgs {
    #[command(flatten)]
    pub(crate) page: SearchPageArgs,
}

#[derive(Args, Debug)]
pub(crate) struct SearchPageArgs {
    #[arg(long)]
    pub(crate) search: Option<String>,
    #[arg(long)]
    pub(crate) limit: Option<u32>,
    #[arg(long)]
    pub(crate) offset: Option<u32>,
}

#[derive(Args, Debug)]
pub(crate) struct AdminListArtifactsArgs {
    #[command(flatten)]
    pub(crate) page: SearchPageArgs,
    #[arg(long)]
    pub(crate) r#type: Option<String>,
    #[arg(long)]
    pub(crate) task_id: Option<String>,
}

#[derive(Args, Debug)]
pub(crate) struct AdminListNotificationsArgs {
    #[arg(long)]
    pub(crate) user_id: Option<String>,
    #[arg(long)]
    pub(crate) email_sent: Option<bool>,
    #[arg(long)]
    pub(crate) start_date: Option<String>,
    #[arg(long)]
    pub(crate) end_date: Option<String>,
    #[command(flatten)]
    pub(crate) page: SearchPageArgs,
}

#[derive(Args, Debug)]
pub(crate) struct AdminListPostsArgs {
    #[command(flatten)]
    pub(crate) page: SearchPageArgs,
    #[arg(long)]
    pub(crate) space_id: Option<String>,
    #[arg(long)]
    pub(crate) published_only: Option<bool>,
}

#[derive(Args, Debug)]
pub(crate) struct CrmCommand {
    #[command(subcommand)]
    pub(crate) command: CrmSubcommand,
}

#[derive(Subcommand, Debug)]
pub(crate) enum CrmSubcommand {
    ListContacts(AdminListContactsArgs),
    ImportContacts(ImportContactsArgs),
}

#[derive(Args, Debug)]
pub(crate) struct AdminListContactsArgs {
    #[command(flatten)]
    pub(crate) page: SearchPageArgs,
    #[arg(long)]
    pub(crate) stage: Option<String>,
    #[arg(long)]
    pub(crate) source: Option<String>,
}

#[derive(Args, Debug)]
pub(crate) struct ImportContactsArgs {
    #[arg(long)]
    pub(crate) contacts_json: String,
    #[arg(long)]
    pub(crate) source: Option<ContactImportSource>,
    #[arg(long)]
    pub(crate) apply_tag_id: Vec<String>,
}

#[derive(Clone, Debug, ValueEnum)]
pub(crate) enum ContactImportSource {
    Manual,
    Import,
    Api,
    Waitlist,
    Signup,
    Referral,
}

impl ContactImportSource {
    pub(crate) fn as_api_value(&self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Import => "import",
            Self::Api => "api",
            Self::Waitlist => "waitlist",
            Self::Signup => "signup",
            Self::Referral => "referral",
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::Cli;

    #[test]
    fn defaults_to_buda_production_api() {
        let cli = Cli::parse_from(["buda", "health"]);

        assert_eq!(cli.base_url, "https://buda.im/api/v1");
    }
}
