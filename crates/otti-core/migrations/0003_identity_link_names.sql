-- Rename identity link columns to subject/child terms (user_version = 3).
ALTER TABLE identity_links RENAME COLUMN vm_reporter TO subject_reporter;
ALTER TABLE identity_links RENAME COLUMN local_id TO child_key;
