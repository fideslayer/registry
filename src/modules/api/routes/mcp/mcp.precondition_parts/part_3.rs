/// Checks that every selected Flow came from the discovery catalog.
fn selected_flows_are_in_catalog(
    selected: &[McpFlowSelection],
    catalog: &[McpFlowSelection],
) -> bool {
    selected.iter().all(|flow| {
        catalog
            .iter()
            .any(|allowed| allowed.id == flow.id && allowed.name == flow.name)
    })
}

#[cfg(test)]
#[path = "../mcp.precondition.tests.rs"]
mod tests;
