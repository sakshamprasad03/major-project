#[cfg(test)]
mod password_tests {
    use iam_platform::services::auth::PasswordService;

    #[test]
    fn test_password_hash_and_verify() {
        let password = "SecurePass1";
        let hash = PasswordService::hash(password).expect("hashing should succeed");

        // Hash must not be the plaintext
        assert_ne!(hash, password);
        // Must start with argon2 identifier
        assert!(hash.starts_with("$argon2"));

        // Correct password should verify
        assert!(PasswordService::verify(password, &hash).expect("verify should not error"));

        // Wrong password should not verify
        assert!(!PasswordService::verify("WrongPassword9", &hash).expect("verify should not error"));
    }

    #[test]
    fn test_password_hashes_are_unique() {
        let password = "SecurePass1";
        let hash1 = PasswordService::hash(password).unwrap();
        let hash2 = PasswordService::hash(password).unwrap();
        // Argon2 uses a random salt per call, so hashes must differ
        assert_ne!(hash1, hash2);
        // Both must still verify
        assert!(PasswordService::verify(password, &hash1).unwrap());
        assert!(PasswordService::verify(password, &hash2).unwrap());
    }

    #[test]
    fn test_password_strength_validation() {
        // Too short
        assert!(PasswordService::validate_strength("Ab1").is_err());
        // No uppercase
        assert!(PasswordService::validate_strength("password1").is_err());
        // No digit
        assert!(PasswordService::validate_strength("PasswordOnly").is_err());
        // Valid
        assert!(PasswordService::validate_strength("ValidPass1").is_ok());
    }
}

#[cfg(test)]
mod jwt_tests {
    use uuid::Uuid;
    use iam_platform::{
        config::JwtConfig,
        services::auth::JwtService,
    };

    fn test_config() -> JwtConfig {
        JwtConfig {
            secret: "super-secret-test-key-that-is-long-enough".to_string(),
            access_token_expiry_secs: 900,
            refresh_token_expiry_secs: 86400,
        }
    }

    #[test]
    fn test_access_token_roundtrip() {
        let config = test_config();
        let user_id = Uuid::new_v4();

        let token = JwtService::generate_access_token(user_id, &config)
            .expect("token generation should succeed");

        let claims = JwtService::decode_access_token(&token, &config)
            .expect("decoding should succeed");

        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.token_type, "access");
    }

    #[test]
    fn test_refresh_token_roundtrip() {
        let config = test_config();
        let user_id = Uuid::new_v4();
        let session_id = Uuid::new_v4();

        let token = JwtService::generate_refresh_token(user_id, session_id, &config)
            .expect("token generation should succeed");

        let claims = JwtService::decode_refresh_token(&token, &config)
            .expect("decoding should succeed");

        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.token_type, "refresh");
        assert_eq!(claims.session_id, session_id.to_string());
    }

    #[test]
    fn test_wrong_secret_rejected() {
        let config = test_config();
        let wrong_config = JwtConfig {
            secret: "wrong-secret".to_string(),
            ..test_config()
        };
        let user_id = Uuid::new_v4();
        let token = JwtService::generate_access_token(user_id, &config).unwrap();

        assert!(JwtService::decode_access_token(&token, &wrong_config).is_err());
    }

    #[test]
    fn test_access_token_rejected_as_refresh() {
        let config = test_config();
        let user_id = Uuid::new_v4();
        let token = JwtService::generate_access_token(user_id, &config).unwrap();

        // Should be rejected because token_type is "access", not "refresh"
        assert!(JwtService::decode_refresh_token(&token, &config).is_err());
    }

    #[test]
    fn test_token_hash_deterministic() {
        use iam_platform::services::auth::hash_token;
        let token = "some-token-value";
        let h1 = hash_token(token);
        let h2 = hash_token(token);
        assert_eq!(h1, h2);
        assert_ne!(h1, token); // not stored plaintext
    }
}

#[cfg(test)]
mod permission_check_tests {
    /// Unit tests for the slugify logic embedded in OrganizationService.
    /// We test the slug generation rules directly.
    #[test]
    fn test_api_key_generation_format() {
        use iam_platform::services::auth::generate_api_key;
        let key = generate_api_key();
        assert!(key.starts_with("iam_"), "key should start with 'iam_'");
        assert!(key.len() > 10, "key should be sufficiently long");
    }

    #[test]
    fn test_api_key_uniqueness() {
        use iam_platform::services::auth::generate_api_key;
        let k1 = generate_api_key();
        let k2 = generate_api_key();
        assert_ne!(k1, k2, "API keys must be unique");
    }
}
