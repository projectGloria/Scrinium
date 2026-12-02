//! Response shapes for the GitHub endpoints we read.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct User {
    pub login: String,
    pub id: i64,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ViewerReposData {
    pub viewer: ViewerRepos,
}

#[derive(Debug, Deserialize)]
pub struct ViewerRepos {
    pub repositories: ReposPage,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReposPage {
    pub page_info: PageInfo,
    pub nodes: Vec<Option<RepoNode>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoNode {
    pub database_id: Option<i64>,
    pub id: String,
    pub name: String,
    pub name_with_owner: String,
    pub owner: Owner,
    pub description: Option<String>,
    pub homepage_url: Option<String>,
    pub repository_topics: Nodes<TopicNode>,
    pub primary_language: Option<Named>,
    pub is_private: bool,
    pub is_fork: bool,
    pub is_archived: bool,
    pub default_branch_ref: Option<BranchRef>,
    pub stargazer_count: i64,
    pub fork_count: i64,
    pub issues: Count,
    pub pull_requests: Count,
    pub latest_issue: Option<Nodes<UpdatedAt>>,
    pub latest_pr: Option<Nodes<UpdatedAt>>,
    pub pushed_at: Option<String>,
    pub updated_at: Option<String>,
    pub url: String,
    pub ssh_url: String,
    pub languages: Option<LanguageConnection>,
}

#[derive(Debug, Deserialize)]
pub struct Owner {
    #[serde(rename = "__typename")]
    pub typename: String,
    pub login: String,
}

#[derive(Debug, Deserialize)]
pub struct Nodes<T> {
    pub nodes: Vec<Option<T>>,
}

#[derive(Debug, Deserialize)]
pub struct TopicNode {
    pub topic: Named,
}

#[derive(Debug, Deserialize)]
pub struct BranchRef {
    pub name: String,
    pub target: Option<CommitTarget>,
}

/// A ref target. Annotated tags point at a `Tag` whose own `target` is the commit.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitTarget {
    pub oid: Option<String>,
    pub tree: Option<Oid>,
    pub committed_date: Option<String>,
    pub target: Option<Box<CommitTarget>>,
}

#[derive(Debug, Deserialize)]
pub struct Oid {
    pub oid: String,
}

#[derive(Debug, Deserialize)]
pub struct Named {
    pub name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Count {
    pub total_count: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatedAt {
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct LanguageConnection {
    pub edges: Vec<Option<LanguageEdge>>,
}

#[derive(Debug, Deserialize)]
pub struct LanguageEdge {
    pub size: i64,
    pub node: LanguageNode,
}

#[derive(Debug, Deserialize)]
pub struct LanguageNode {
    pub name: String,
    pub color: Option<String>,
}

/// Parses GitHub's `YYYY-MM-DDTHH:MM:SSZ` timestamps into Unix seconds.
pub fn parse_timestamp(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, se) = (num(11..13)?, num(14..16)?, num(17..19)?);
    // Days from civil date (Howard Hinnant's algorithm).
    let y = if mo <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3600 + mi * 60 + se)
}

#[cfg(test)]
mod tests {
    use super::parse_timestamp;

    #[test]
    fn parses_github_timestamps() {
        assert_eq!(parse_timestamp("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_timestamp("2024-02-29T12:34:56Z"), Some(1_709_210_096));
        assert_eq!(parse_timestamp("garbage"), None);
    }
}

// ── REST: contents / blobs ────────────────────────────────────────────────

/// `GET /repos/{o}/{r}/readme` and `/contents/{path}` (file variant).
#[derive(Debug, Deserialize)]
pub struct ContentFile {
    pub path: String,
    pub sha: String,
    pub size: i64,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub encoding: String,
}

/// `GET /repos/{o}/{r}/git/blobs/{sha}`.
#[derive(Debug, Deserialize)]
pub struct GitBlob {
    pub content: String,
    pub encoding: String,
}

// ── GraphQL: directory listings (icon discovery, workflow files) ──────────

#[derive(Debug, Deserialize)]
pub struct RepoDirsData {
    pub repository: Option<std::collections::HashMap<String, Option<TreeObj>>>,
}

#[derive(Debug, Deserialize)]
pub struct TreeObj {
    #[serde(default)]
    pub entries: Vec<TreeEntry>,
}

#[derive(Debug, Deserialize)]
pub struct TreeEntry {
    pub name: String,
    pub path: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub oid: String,
    pub object: Option<BlobInfo>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlobInfo {
    pub byte_size: Option<i64>,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WorkflowFilesData {
    pub repository: Option<WorkflowFilesRepo>,
}

#[derive(Debug, Deserialize)]
pub struct WorkflowFilesRepo {
    pub object: Option<TreeObj>,
}

// ── REST: Actions ─────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct WorkflowList {
    pub workflows: Vec<WorkflowDto>,
}

#[derive(Debug, Deserialize)]
pub struct WorkflowDto {
    pub id: i64,
    pub name: String,
    pub path: String,
    pub state: String,
    pub html_url: String,
}

#[derive(Debug, Deserialize)]
pub struct RunList {
    pub workflow_runs: Vec<RunDto>,
}

#[derive(Debug, Deserialize)]
pub struct RunDto {
    pub id: i64,
    pub workflow_id: i64,
    pub name: Option<String>,
    pub display_title: Option<String>,
    pub run_number: i64,
    pub event: String,
    pub status: Option<String>,
    pub conclusion: Option<String>,
    pub head_branch: Option<String>,
    pub actor: Option<Actor>,
    pub html_url: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct Actor {
    pub login: String,
}

// ── Branches, tags, trees ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct RepoRefsData {
    pub repository: Option<RepoRefs>,
}

#[derive(Debug, Deserialize)]
pub struct RepoRefs {
    pub branches: RefConnection,
    pub tags: RefConnection,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefConnection {
    pub total_count: i64,
    pub nodes: Vec<Option<RefNode>>,
}

#[derive(Debug, Deserialize)]
pub struct RefNode {
    pub name: String,
    pub target: Option<CommitTarget>,
}

/// `GET /repos/{o}/{r}/git/trees/{sha}?recursive=1`.
#[derive(Debug, Deserialize)]
pub struct GitTree {
    #[serde(default)]
    pub truncated: bool,
    pub tree: Vec<GitTreeItem>,
}

#[derive(Debug, Deserialize)]
pub struct GitTreeItem {
    pub path: String,
    pub mode: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub sha: String,
    pub size: Option<i64>,
}

// ── GraphQL: issues and pull requests ────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct IssueListData {
    pub repository: Option<IssueListRepo>,
}

#[derive(Debug, Deserialize)]
pub struct IssueListRepo {
    pub items: IssueConnection,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueConnection {
    pub page_info: PageInfo,
    pub nodes: Vec<Option<IssueNode>>,
}

#[derive(Debug, Deserialize)]
pub struct IssueDetailData {
    pub repository: Option<IssueDetailRepo>,
}

#[derive(Debug, Deserialize)]
pub struct IssueDetailRepo {
    pub item: Option<IssueNode>,
}

/// An issue or a pull request, from a list or from the detail query (PR-only and
/// detail-only fields are absent elsewhere).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueNode {
    #[serde(rename = "__typename")]
    pub typename: Option<String>,
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub state: String,
    pub state_reason: Option<String>,
    #[serde(default)]
    pub is_draft: bool,
    pub url: String,
    pub created_at: String,
    pub updated_at: String,
    pub closed_at: Option<String>,
    pub merged_at: Option<String>,
    pub author: Option<AuthorNode>,
    pub comments: CommentConnection,
    pub labels: Option<Nodes<LabelNode>>,
    pub head_ref_name: Option<String>,
    pub base_ref_name: Option<String>,
    pub commits: Option<Nodes<CommitWrap>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorNode {
    pub login: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentConnection {
    pub total_count: i64,
    #[serde(default)]
    pub nodes: Vec<Option<CommentNode>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentNode {
    pub id: String,
    pub author: Option<AuthorNode>,
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct LabelNode {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CommitWrap {
    pub commit: CommitRollup,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitRollup {
    pub status_check_rollup: Option<Rollup>,
}

#[derive(Debug, Deserialize)]
pub struct Rollup {
    pub state: String,
    pub contexts: Option<Nodes<CheckContext>>,
}

/// A `CheckRun` (name/status/conclusion) or a commit `StatusContext` (context/state).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckContext {
    pub name: Option<String>,
    pub status: Option<String>,
    pub conclusion: Option<String>,
    pub details_url: Option<String>,
    pub context: Option<String>,
    pub state: Option<String>,
    pub target_url: Option<String>,
}

/// The repository GitHub returns from `POST /user/repos` (REST shape).
#[derive(Debug, Deserialize)]
pub struct RestRepo {
    pub id: i64,
    pub node_id: String,
    pub name: String,
    pub full_name: String,
    pub owner: RestOwner,
    pub description: Option<String>,
    pub homepage: Option<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    pub language: Option<String>,
    pub private: bool,
    pub fork: bool,
    #[serde(default)]
    pub archived: bool,
    pub default_branch: Option<String>,
    #[serde(default)]
    pub stargazers_count: i64,
    #[serde(default)]
    pub forks_count: i64,
    #[serde(default)]
    pub open_issues_count: i64,
    pub pushed_at: Option<String>,
    pub updated_at: Option<String>,
    pub html_url: String,
    pub ssh_url: String,
    pub clone_url: String,
}

#[derive(Debug, Deserialize)]
pub struct RestOwner {
    pub login: String,
    #[serde(rename = "type")]
    pub kind: String,
}

/// An entry of `GET /licenses`.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct LicenseInfo {
    pub key: String,
    pub name: String,
}

// ── REST: Releases ────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ReleaseDto {
    pub id: i64,
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    pub author: Option<ReleaseAuthorDto>,
    pub html_url: String,
    pub created_at: String,
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<ReleaseAssetDto>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseAuthorDto {
    pub login: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseAssetDto {
    pub id: i64,
    pub name: String,
    pub size: i64,
    pub download_count: i64,
    pub browser_download_url: String,
    pub content_type: Option<String>,
}
