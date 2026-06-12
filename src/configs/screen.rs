#[cfg(feature = "mock-screen")]
use crate::agents::screen::{screen_agent, screens::mock_screen::MockScreen};

#[cfg(feature = "mock-screen")]
pub async fn get_screen_agent_config() -> screen_agent::Config<MockScreen> {
    use crate::agents::screen::{screen_agent, screens::mock_screen::MockScreen};

    let screen = MockScreen::new().await;
    screen_agent::Config { screen }
}
