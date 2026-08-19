-- Backfill the required safe Mermaid source into existing Flow JSON payloads.
UPDATE flows
SET data = jsonb_set(
    data::jsonb,
    '{mermaid_flowchart}',
    to_jsonb(
        format(
            E'flowchart TD\n    Start --> Flow["%s"] --> Complete',
            replace(
                replace(
                    regexp_replace(coalesce(data::jsonb ->> 'name', ''), '\\s+', ' ', 'g'),
                    '\\',
                    '\\\\'
                ),
                '"',
                '\\"'
            )
        )
    )
)::text
WHERE coalesce(btrim(data::jsonb ->> 'mermaid_flowchart'), '') = '';
