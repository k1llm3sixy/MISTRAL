use thiserror::Error;

#[derive(Debug, Error)]
pub enum MistralError {
    #[error("Не удалось создать клиент: {0}")]
    CreateClient(String),

    #[error("Не удалось запустить клиент: {0}")]
    StartClient(String),

    #[error("Не удалось обновить канал статуса: {0}")]
    UpdateStatusChannel(String),

    #[error("Не удалось обновить канал игроков: {0}")]
    UpdatePlayersChannel(String),

    #[error("Не удалось уведомить пользователя об удалении сообщения: {0}")]
    NotifyUserMessageDeleted(String),

    #[error("Игрока {0} еще нет в базе данных")]
    UserNotExist(String),

    #[error("Ошибка базы данных: {0}")]
    Database(#[from] tokio_rusqlite::Error),

    #[error("Некорректный формат строки: {0}")]
    InvalidFormat(String),
}
