CREATE TABLE workspace_import_plans (
    id uuid PRIMARY KEY,
    workspace_id text NOT NULL,
    document jsonb NOT NULL,
    fingerprint text NOT NULL,
    status text NOT NULL CHECK (status IN ('pending', 'applying', 'applied', 'denied')),
    created_at timestamptz NOT NULL DEFAULT now(),
    decided_at timestamptz
);

CREATE INDEX workspace_import_plans_workspace_status_idx
    ON workspace_import_plans (workspace_id, status);
