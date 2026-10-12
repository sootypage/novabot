pub fn parse_channel_id(input: &str) -> u64 {
    input
        .trim_start_matches('<')
        .trim_start_matches('#')
        .trim_end_matches('>')
        .parse()
        .unwrap_or(0)
}

pub fn parse_role_id(input: &str) -> u64 {
    input
        .trim_start_matches('<')
        .trim_start_matches('@')
        .trim_start_matches('&')
        .trim_end_matches('>')
        .parse()
        .unwrap_or(0)
}

pub fn parse_user_id(input: &str) -> u64 {
    input
        .trim_start_matches('<')
        .trim_start_matches('@')
        .trim_start_matches('!')
        .trim_end_matches('>')
        .parse()
        .unwrap_or(0)
}
