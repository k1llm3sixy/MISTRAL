package org.k1llm3sixy.mistral.service

import org.k1llm3sixy.mistral.platform.MistralPlatform

class MistralServiceImpl : IMistralService {
    override suspend fun uploadScreenshot(path: String, nickname: String, coords: String): Result<Unit> {
        return MistralPlatform.sendScreenshot(path, nickname, coords)
    }

    override suspend fun uploadSchematic(path: String, nickname: String): Result<Unit> {
        return MistralPlatform.sendSchematic(path, nickname)
    }
}