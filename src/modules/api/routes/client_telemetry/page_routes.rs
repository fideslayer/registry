/// Next.js page templates, without a workspace prefix.
#[rustfmt::skip]
const PAGES: [&str; 47] = [
    "/", "/assistant", "/auth/callback", "/callback", "/confidence-speedometer",
    "/dynamic-dashboard", "/environments", "/flows/[flowId]", "/oauth/mcp/authorize",
    "/onboarding", "/release-review", "/reports", "/reports/new", "/reports/[reportId]", "/runs",
    "/runs/new", "/runs/[runId]", "/settings", "/user-settings", "/user-settings/token-access",
    "/workspace/new", "/[userId]/workspace/new", "/systems/new", "/systems/new/done", "/systems/[systemId]",
    "/systems/[systemId]/enforcement-off", "/systems/[systemId]/environments",
    "/systems/[systemId]/flow", "/systems/[systemId]/flow/new", "/systems/[systemId]/flows",
    "/systems/[systemId]/flows/[flowId]", "/systems/[systemId]/misses/new",
    "/systems/[systemId]/misses/[missId]", "/systems/[systemId]/no-run",
    "/systems/[systemId]/not-applicable", "/systems/[systemId]/reports",
    "/systems/[systemId]/reports/new", "/systems/[systemId]/reports/[reportId]",
    "/systems/[systemId]/runs", "/systems/[systemId]/runs/history",
    "/systems/[systemId]/runs/new", "/systems/[systemId]/runs/[runId]",
    "/systems/[systemId]/runs/[runId]/report",
    "/systems/[systemId]/runs/[runId]/report/metadata",
    "/systems/[systemId]/runs/[runId]/report/flows/[flowId]",
    "/systems/[systemId]/runs/[runId]/verdict", "/systems/[systemId]/settings",
];

/// Workspace prefixes that the web app puts before a page template.
const PREFIXES: [&str; 3] =
    ["/workspaces/[workspaceId]", "/workspace/[workspaceName]", "/[workspaceName]"];

/// Whether the route is a page template, with or without a workspace prefix.
pub(super) fn is_page(route: &str) -> bool {
    PAGES.contains(&route)
        || PREFIXES.iter().any(|prefix| {
            route.strip_prefix(prefix).is_some_and(|rest| rest.is_empty() || PAGES.contains(&rest))
        })
}
