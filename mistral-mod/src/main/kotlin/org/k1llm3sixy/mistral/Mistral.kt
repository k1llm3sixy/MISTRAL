package org.k1llm3sixy.mistral

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.k1llm3sixy.mistral.service.MistralServiceImpl

object Mistral {
    private val job = SupervisorJob()
    val scope = CoroutineScope(Dispatchers.IO + job)

    val service = MistralServiceImpl()

    fun stop() {
        job.cancel()
    }
}