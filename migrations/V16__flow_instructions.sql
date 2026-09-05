-- Rename the persisted Flow instruction field without retaining the retired `skill` key.
UPDATE flows
SET data = (jsonb_set(
    data::jsonb,
    '{instructions}',
    data::jsonb -> 'skill',
    true
) - 'skill')::text
WHERE data::jsonb ? 'skill';
