/// Minimal Swagger UI shell served by the product API.
pub(super) const SWAGGER_UI_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>FidesLayer API Swagger UI</title>
  <style>@import url("https://unpkg.com/swagger-ui-dist@5/swagger-ui.css");</style>
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>window.onload = () => SwaggerUIBundle({ url: '/api-docs/openapi.json', dom_id: '#swagger-ui' });</script>
</body>
</html>"#;
