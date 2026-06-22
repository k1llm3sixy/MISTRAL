use serde::Deserialize;
use serenity::model::id::ChannelId;

pub trait Channel {
    fn id(&self) -> ChannelId;
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct ChannelConfig {
    pub screenshots: i64,
    pub schematics: i64,
}

pub struct ChannelWrapper(pub i64);

#[derive(Debug, Deserialize, Clone, Default)]
pub struct BotConfig {
    pub channels: ChannelConfig,
}

impl Channel for ChannelWrapper {
    fn id(&self) -> ChannelId {
        ChannelId::new(self.0 as u64)
    }
}
