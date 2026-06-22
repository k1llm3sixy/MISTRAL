package org.k1llm3sixy.mistral.platform

import org.slf4j.LoggerFactory

object MistralPlatform {
    private val logger = LoggerFactory.getLogger("Mistral")

    fun onPlayerDisconnect(nickname: String): Result<Unit> {
        val err = NativeLib.send_disconnect(nickname)

        return if (err != null) {
            logger.error("Ошибка фиксации логаута для $nickname: $err")
            Result.failure(Exception(err))
        } else {
            logger.info("Логаут успешно отправлен на API сервер.")
            Result.success(Unit)
        }
    }

    fun sendScreenshot(filePath: String, nickname: String, position: String, description: String): Result<Unit> {
        val err = NativeLib.send_screenshot(filePath, nickname, position, description)

        return if (err != null) {
            logger.error("Ошибка отправки скриншота: $err")
            Result.failure(Exception(err))
        } else {
            logger.info("Скриншот [$filePath] успешно улетел в Discord.")
            Result.success(Unit)
        }
    }

    fun sendSchematic(filePath: String, nickname: String): Result<Unit> {
        logger.info("Передаем схему на парсинг в Rust: {}", filePath)
        val err = NativeLib.send_schematic(filePath, nickname)

        return if (err != null) {
            logger.error("Ошибка обработки схемы: {}", err)
            Result.failure(Exception(err))
        } else {
            logger.info("Файл схемы успешно обработан и загружен в Discord.")
            Result.success(Unit)
        }
    }

    fun sendLink(code: Int, uuid: String): Result<Unit> {
        val err = NativeLib.send_link(code, uuid)

        return if (err != null) {
            logger.error("Ошибка привязки: {}", err)
            Result.failure(Exception(err))
        } else {
            logger.info("Привязка успешно выполнена")
            Result.success(Unit)
        }
    }

    fun initRpc() {
        try {
            NativeLib.init_rpc()
            logger.info("Discord RPC успешно инициализирован")
        } catch (e: Throwable) {
            logger.error("Не удалось запустить RPC: ${e.message}")
        }
    }
}