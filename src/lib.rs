#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Kind {
    Spirit,
    Intent,
    Vision,
    Knowledge,
    Role,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Subject(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Subject {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Version(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ModuleName {
    pub kind: Kind,
    pub subject: Subject,
    pub version: Version,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Path(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Path {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ModuleSource {
    Repository(Repository),
    Directory(Path),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Repository(pub Path);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Repository {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct WorkspacePath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for WorkspacePath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Workspace(pub WorkspacePath);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Workspace {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RelativePath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RelativePath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SourceRevision(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SourceRevision {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PublicationRevision(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct GenerationId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for GenerationId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Harness {
    Claude,
    Codex,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Owner {
    UserId(translator::UserId),
    PeerId(translator::PeerId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RepositoryState {
    pub repository: Repository,
    pub source_revision: SourceRevision,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Found(pub alloc::vec::Vec<ModuleName>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Missing(pub alloc::vec::Vec<ModuleName>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Resolution {
    pub found: Found,
    pub missing: Missing,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FurnishRequest {
    pub workspace: Workspace,
    pub harness: Harness,
    pub module_name_vector: alloc::vec::Vec<ModuleName>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Placement {
    SystemPrompt,
    Skills,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SystemPromptPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SystemPromptPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SkillsPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SkillsPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FurnishedPaths {
    pub system_prompt_path: SystemPromptPath,
    pub skills_path: SkillsPath,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FurnishedWorkspace {
    pub workspace: Workspace,
    pub generation_id: GenerationId,
    pub publication_revision: PublicationRevision,
    pub furnished_paths: FurnishedPaths,
    pub found: Found,
    pub missing: Missing,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ExecutablePath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ExecutablePath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PeerList(pub alloc::vec::Vec<translator::PeerBinding>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SourceOperation {
    Registering,
    Snapshotting,
    Resolving,
    Watching,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FileOperation {
    Reading,
    Staging,
    Linking,
    Replacing,
    Inspecting,
    Cleaning,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum MatrixOperation {
    Loading,
    Recording,
    BeginningPublication,
    CompletingPublication,
    AfterPublication,
    Recovering,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ExitStatus(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Diagnostic {
    pub executable_path: ExecutablePath,
    pub exit_status_option: core::option::Option<ExitStatus>,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum InvalidPlacement {
    Unknown(alloc::string::String),
    NonScalar,
    Duplicate,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct InvalidModule {
    pub module_name: ModuleName,
    pub relative_path: RelativePath,
    pub invalid_placement: InvalidPlacement,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Ambiguous_Data {
    pub module_name: ModuleName,
    pub module_source_vector: alloc::vec::Vec<ModuleSource>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Unreadable_Data {
    pub path: Path,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SourceEvidence {
    NotRepository,
    MainUnavailable,
    RevisionUnavailable,
    InvalidModule(InvalidModule),
    Ambiguous(Ambiguous_Data),
    Translator(Diagnostic),
    Unreadable(Unreadable_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SourceFailure {
    pub module_source: ModuleSource,
    pub source_operation: SourceOperation,
    pub source_evidence: SourceEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OutsideBoundary_Data {
    pub first_relative_path: RelativePath,
    pub second_relative_path: RelativePath,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Conflict_Data {
    pub first_publication_revision_option: core::option::Option<PublicationRevision>,
    pub second_publication_revision_option: core::option::Option<PublicationRevision>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FileEvidence {
    OutsideBoundary(OutsideBoundary_Data),
    PermissionDenied,
    MissingRequired(RelativePath),
    Conflict(Conflict_Data),
    Translator(Diagnostic),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FileFailure {
    pub workspace: Workspace,
    pub file_operation: FileOperation,
    pub file_evidence: FileEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum MatrixEvidence {
    Unavailable,
    Corrupt,
    Conflict,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MatrixFailure {
    pub matrix_operation: MatrixOperation,
    pub matrix_evidence: MatrixEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RefusalKind {
    Source,
    File,
    Matrix,
    NotAuthorized,
    SubscriberCapacityReached,
    NotReady,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefurnishFailure {
    pub workspace: Workspace,
    pub refusal_kind: RefusalKind,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CleanupFailure {
    pub workspace: Workspace,
    pub generation_id: GenerationId,
    pub publication_revision: PublicationRevision,
    pub file_failure: FileFailure,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MatrixAfterPublication {
    pub workspace: Workspace,
    pub generation_id: GenerationId,
    pub publication_revision: PublicationRevision,
    pub matrix_failure: MatrixFailure,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ChangedModules(pub alloc::vec::Vec<ModuleName>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefurnishedWorkspaces(pub alloc::vec::Vec<Workspace>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SourceChange {
    pub module_source: ModuleSource,
    pub changed_modules: ChangedModules,
    pub refurnished_workspaces: RefurnishedWorkspaces,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Workspaces(pub alloc::vec::Vec<FurnishedWorkspace>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Furnishing {
    FurnishedWorkspace(FurnishedWorkspace),
    RefurnishFailure(RefurnishFailure),
    CleanupFailure(CleanupFailure),
    MatrixAfterPublication(MatrixAfterPublication),
    SourceChange(SourceChange),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refusal {
    SourceFailure(SourceFailure),
    FileFailure(FileFailure),
    MatrixFailure(MatrixFailure),
    NotAuthorized(translator::Caller),
    SubscriberCapacityReached(i64),
    NotReady,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Register(ModuleSource),
    Resolve(alloc::vec::Vec<ModuleName>),
    Furnish(FurnishRequest),
    Subscribe,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Registered(ModuleSource),
    Resolved(Resolution),
    Furnished(FurnishedWorkspace),
    Subscribed(signal::Frame<Workspaces, Furnishing>),
    MatrixAfterPublication(MatrixAfterPublication),
    Refused(Refusal),
    Unobserved(nexus::Unobserved),
}
#[rustfmt::skip]
#[allow(clippy::large_enum_variant)]
pub enum Answer {
    Once(Output),
    Subscribed(signal::Stream<Workspaces, Furnishing>),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn register(
        &self,
        module_source: &ModuleSource,
    ) -> core::result::Result<ModuleSource, Output>;
    fn resolve(
        &self,
        module_name_vector: &alloc::vec::Vec<ModuleName>,
    ) -> core::result::Result<Resolution, Output>;
    fn furnish(
        &self,
        furnish_request: &FurnishRequest,
    ) -> core::result::Result<FurnishedWorkspace, Output>;
    fn subscribe(
        &self,
    ) -> core::result::Result<signal::Stream<Workspaces, Furnishing>, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Answer {
        match self {
            Input::Register(carried) => {
                Answer::Once(
                    nexus
                        .register(carried)
                        .map_or_else(|refusal| refusal, Output::Registered),
                )
            }
            Input::Resolve(carried) => {
                Answer::Once(
                    nexus
                        .resolve(carried)
                        .map_or_else(|refusal| refusal, Output::Resolved),
                )
            }
            Input::Furnish(carried) => {
                Answer::Once(
                    nexus
                        .furnish(carried)
                        .map_or_else(|refusal| refusal, Output::Furnished),
                )
            }
            Input::Subscribe => {
                nexus.subscribe().map_or_else(Answer::Once, Answer::Subscribed)
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(1462048502016663194i64),
    &[::translator::DIGEST, ::nexus::DIGEST],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = DIGEST;
}
/// A subscription's state follows each furnishing: a workspace furnished anew
/// replaces the one held for it, or is taken in when none is held; a refused
/// refurnish, a failed cleanup, a Matrix failure after publication and a
/// source's change leave the furnished workspaces as they are: the workspaces
/// a change furnished again each arrive as their own furnishing.
impl signal::Following for Workspaces {
    type Change = Furnishing;

    fn after(workspaces: Self, furnishing: Furnishing) -> Self {
        let Workspaces(mut furnished) = workspaces;
        if let Furnishing::FurnishedWorkspace(workspace) = furnishing {
            match furnished
                .iter()
                .position(|held| held.workspace == workspace.workspace)
            {
                Some(at) => furnished[at] = workspace,
                None => {
                    furnished.push(workspace);
                    furnished.sort_by_key(|held| held.workspace.0 .0.clone());
                }
            }
        }
        Workspaces(furnished)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use signal::{ByteViewable, Following, Frame, Restorable, Signal, Signalizable};

    fn furnished(path: &str, revision: i64) -> FurnishedWorkspace {
        FurnishedWorkspace {
            workspace: Workspace(WorkspacePath(path.into())),
            generation_id: GenerationId("sha256:one".into()),
            publication_revision: PublicationRevision(revision),
            furnished_paths: FurnishedPaths {
                system_prompt_path: SystemPromptPath(format!(
                    "{path}/.belief/current/model-instructions.md"
                )),
                skills_path: SkillsPath(format!("{path}/.agents/skills")),
            },
            found: Found(vec![ModuleName {
                kind: Kind::Vision,
                subject: Subject("nexus".into()),
                version: Version(0),
            }]),
            missing: Missing(vec![ModuleName {
                kind: Kind::Knowledge,
                subject: Subject("missing".into()),
                version: Version(0),
            }]),
        }
    }

    #[test]
    fn inputs_and_outputs_restore_through_validated_signal() {
        let input = Input::Furnish(FurnishRequest {
            workspace: Workspace(WorkspacePath("/tmp/work".into())),
            harness: Harness::Codex,
            module_name_vector: vec![ModuleName {
                kind: Kind::Vision,
                subject: Subject("nexus".into()),
                version: Version(0),
            }],
        });
        let archived = input.signalize().expect("archive public input");
        assert_eq!(
            Signal::<Input>::from(archived.bytes().to_vec())
                .restore()
                .unwrap(),
            input
        );

        let output = Output::Furnished(furnished("/tmp/work", 7));
        let archived = output.signalize().expect("archive public output");
        assert_eq!(
            Signal::<Output>::from(archived.bytes().to_vec())
                .restore()
                .unwrap(),
            output
        );
    }

    #[test]
    fn every_subscription_frame_restores_through_validated_signal() {
        for frame in [
            Frame::Opened(Workspaces(vec![furnished("/tmp/work", 7)])),
            Frame::Changed(Furnishing::FurnishedWorkspace(furnished("/tmp/work", 8))),
            Frame::Changed(Furnishing::RefurnishFailure(RefurnishFailure {
                workspace: Workspace(WorkspacePath("/tmp/work".into())),
                refusal_kind: RefusalKind::Source,
            })),
            Frame::Changed(Furnishing::SourceChange(change())),
            Frame::Lagged(Workspaces(Vec::new())),
        ] {
            let output = Output::Subscribed(frame);
            let archived = output.signalize().expect("archive subscription frame");
            assert_eq!(
                Signal::<Output>::from(archived.bytes().to_vec())
                    .restore()
                    .unwrap(),
                output
            );
        }
    }

    #[test]
    fn every_unobserved_emission_restores_through_validated_signal() {
        for unobserved in [
            nexus::Unobserved::Unsubmitted,
            nexus::Unobserved::Rejection(nexus::Rejection::Unadmitted),
            nexus::Unobserved::Rejection(nexus::Rejection::Undecodable),
            nexus::Unobserved::Unanswered,
        ] {
            let output = Output::Unobserved(unobserved);
            let archived = output.signalize().expect("archive unobserved emission");
            assert_eq!(
                Signal::<Output>::from(archived.bytes().to_vec())
                    .restore()
                    .unwrap(),
                output
            );
        }
    }

    #[test]
    fn register_and_its_answers_preserve_the_source_kind_at_the_same_path() {
        let path = Path("/example/modules".into());
        let repository = ModuleSource::Repository(Repository(path.clone()));
        let directory = ModuleSource::Directory(path);
        assert_ne!(repository, directory);
        for source in [repository, directory] {
            let input = Input::Register(source.clone());
            let signal = input.signalize().unwrap();
            assert_eq!(
                Signal::<Input>::from(signal.bytes().to_vec())
                    .restore()
                    .unwrap(),
                input
            );
            let output = Output::Registered(source);
            let signal = output.signalize().unwrap();
            assert_eq!(
                Signal::<Output>::from(signal.bytes().to_vec())
                    .restore()
                    .unwrap(),
                output
            );
        }
    }

    fn change() -> SourceChange {
        SourceChange {
            module_source: ModuleSource::Repository(Repository(Path("/git/psyche-belief".into()))),
            changed_modules: ChangedModules(vec![ModuleName {
                kind: Kind::Vision,
                subject: Subject("nexus".into()),
                version: Version(1),
            }]),
            refurnished_workspaces: RefurnishedWorkspaces(vec![Workspace(WorkspacePath(
                "/tmp/a".into(),
            ))]),
        }
    }

    #[test]
    fn a_source_s_change_leaves_the_furnished_workspaces_as_they_are() {
        let state = Workspaces(vec![furnished("/tmp/a", 1)]);
        assert_eq!(
            Workspaces::after(state.clone(), Furnishing::SourceChange(change())),
            state
        );
    }

    #[test]
    fn a_workspace_furnished_anew_replaces_the_one_held() {
        let state = Workspaces(vec![furnished("/tmp/a", 1), furnished("/tmp/b", 1)]);
        let state = Workspaces::after(
            state,
            Furnishing::FurnishedWorkspace(furnished("/tmp/b", 2)),
        );
        assert_eq!(
            state,
            Workspaces(vec![furnished("/tmp/a", 1), furnished("/tmp/b", 2)])
        );
    }

    #[test]
    fn a_workspace_not_yet_held_is_taken_in_in_path_order() {
        let state = Workspaces(vec![furnished("/tmp/c", 1)]);
        let state = Workspaces::after(
            state,
            Furnishing::FurnishedWorkspace(furnished("/tmp/a", 1)),
        );
        assert_eq!(
            state,
            Workspaces(vec![furnished("/tmp/a", 1), furnished("/tmp/c", 1)])
        );
    }

    #[test]
    fn a_failure_leaves_the_furnished_workspaces_as_they_are() {
        let state = Workspaces(vec![furnished("/tmp/a", 1)]);
        let after = Workspaces::after(
            state.clone(),
            Furnishing::RefurnishFailure(RefurnishFailure {
                workspace: Workspace(WorkspacePath("/tmp/a".into())),
                refusal_kind: RefusalKind::File,
            }),
        );
        assert_eq!(after, state);
    }

    #[test]
    fn configured_peer_binding_carries_shared_identity() {
        let binding = translator::PeerBinding {
            peer_id: translator::PeerId("flow".into()),
            peer_identity: translator::PeerIdentity {
                user_id: translator::UserId(1000),
                process_id: translator::ProcessId(42),
            },
        };
        let caller = translator::Caller {
            process_id: binding.peer_identity.process_id,
            user_id: binding.peer_identity.user_id,
        };
        assert_eq!(binding.peer_id, translator::PeerId("flow".into()));
        assert_eq!(caller.process_id, translator::ProcessId(42));
    }
}
