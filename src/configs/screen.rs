#[cfg(feature = "mock-screen")]
pub async fn get_screen_agent_config() -> screen_agent::Config<MockScreen> {
    let screen = MockScreen::new().await;
    screen_agent::Config { screen }
}
