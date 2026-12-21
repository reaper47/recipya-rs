ALTER TABLE user_settings DROP CONSTRAINT IF EXISTS user_settings_credentials_source_not_self;
ALTER TABLE user_settings DROP COLUMN IF EXISTS provider_credentials_source_user_id;
ALTER TABLE reports_logs
  DROP CONSTRAINT reports_logs_recipe_id_fkey,
  ADD CONSTRAINT reports_logs_recipe_id_fkey
    FOREIGN KEY (recipe_id) REFERENCES recipes (id) ON DELETE CASCADE;

DROP TRIGGER IF EXISTS update_users_updated_at ON user_api_keys;

-- safety-assured:start
DROP TABLE IF EXISTS user_api_providers_endpoints RESTRICT;
-- safety-assured:end

-- safety-assured:start
DROP TABLE IF EXISTS user_api_keys RESTRICT;
-- safety-assured:end

-- safety-assured:start
DROP TABLE IF EXISTS api_providers RESTRICT;
-- safety-assured:end

-- safety-assured:start
DROP TABLE IF EXISTS api_provider_category RESTRICT;
-- safety-assured:end

DELETE FROM report_types_tertiary
WHERE name IN (
    'anthropic',
    'deepseek',
    'fireworks',
    'gemini',
    'github_copilot',
    'llamaCpp',
    'ollama',
    'ollama_cloud',
    'omlx',
    'openaI',
    'together',
    'xai'
);

DELETE FROM report_types_secondary
WHERE name = 'ai';

DELETE FROM report_types_primary
WHERE name = 'digitise';

SELECT setval(
  pg_get_serial_sequence('report_types_primary', 'id'),
  (SELECT COALESCE(MAX(id), 1) FROM report_types_primary),
  (SELECT MAX(id) IS NOT NULL FROM report_types_primary)
);

SELECT setval(
  pg_get_serial_sequence('report_types_secondary', 'id'),
  (SELECT COALESCE(MAX(id), 1) FROM report_types_secondary),
  (SELECT MAX(id) IS NOT NULL FROM report_types_secondary)
);

SELECT setval(
  pg_get_serial_sequence('report_types_tertiary', 'id'),
  (SELECT COALESCE(MAX(id), 1) FROM report_types_tertiary),
  (SELECT MAX(id) IS NOT NULL FROM report_types_tertiary)
);
