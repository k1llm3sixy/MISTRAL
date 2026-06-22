package org.k1llm3sixy.mistral.service

interface IMistralService {
    suspend fun uploadScreenshot(path: String, nickname: String, coords: String, description: String): Result<Unit>
    suspend fun uploadSchematic(path: String, nickname: String): Result<Unit>
    suspend fun sendLink(code: Int, uuid: String): Result<Unit>
}