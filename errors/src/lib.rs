#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    IO(#[from] std::io::Error),
    
    #[error(transparent)]
    DiscordFramework(#[from] serenity::Error),
    
    #[error("{0}")]
    General(String),
    
}
