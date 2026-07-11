pub fn validate_username(username: &str) -> Result<(), &'static str> {
    if username.len() < 2 || username.len() > 32 {
        return Err("username must contain 2 to 32 characters");
    }

    let mut characters = username.chars();
    if !characters
        .next()
        .is_some_and(|character| character.is_ascii_lowercase())
    {
        return Err("username must start with a lowercase letter");
    }

    if !characters.all(|character| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-'
            || character == '_'
    }) {
        return Err(
            "username may only contain lowercase letters, numbers, hyphens, and underscores",
        );
    }

    Ok(())
}

pub fn validate_password(password: &str) -> Result<(), &'static str> {
    if password.chars().count() < 8 {
        return Err("password must contain at least 8 characters");
    }

    if password.contains('\n') || password.contains('\r') || password.contains('\0') {
        return Err("password contains an unsupported character");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{validate_password, validate_username};

    #[test]
    fn accepts_a_normal_username() {
        assert_eq!(validate_username("okemo-user_2"), Ok(()));
    }

    #[test]
    fn rejects_invalid_usernames() {
        assert!(validate_username("a").is_err());
        assert!(validate_username("Root").is_err());
        assert!(validate_username("2okemo").is_err());
        assert!(validate_username("okemo user").is_err());
        assert!(validate_username(&"a".repeat(33)).is_err());
    }

    #[test]
    fn validates_password_length_and_content() {
        assert_eq!(validate_password("okemodos"), Ok(()));
        assert!(validate_password("short").is_err());
        assert!(validate_password("password\n").is_err());
    }
}
