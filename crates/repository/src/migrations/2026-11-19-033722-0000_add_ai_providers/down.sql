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
