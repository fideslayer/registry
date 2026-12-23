-- Link one Registry System to many GitHub repositories. Every existing link stays.
-- One repository is linked to one System at most once; the same repository may be linked to other Systems.
ALTER TABLE system_github_repositories
    DROP CONSTRAINT system_github_repositories_pkey,
    ADD PRIMARY KEY (system_id, github_repository_id);
