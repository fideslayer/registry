# Optional Flowchart source

`mermaid_flowchart` is an optional, Registry-owned Flow field. It is accepted by the Flow API and remains available to authorized MCP clients; it is not a required part of manual Flow creation or editing in the product UI.

## Current authoring boundary

- Product users do not create or edit Mermaid source in the web UI.
- Authorized MCP clients may supply safe Mermaid `flowchart` or `graph` source through the existing Flow create/update API contract.
- Registry validates supplied source before persisting it and omits an absent source from Flow responses and workspace exports.

## Planned producer

A future FidesLayer agent will generate or update this source from the Flow definition. That agent must use the Registry/MCP API, present reviewable changes where product policy requires it, and remain subject to the same validation and System authorization boundary. The web UI must continue to render product-owned data rather than becoming a second authoring surface.
