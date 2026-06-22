package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.arguments.IntegerArgumentType
import com.mojang.brigadier.builder.LiteralArgumentBuilder
import com.mojang.brigadier.context.CommandContext
import kotlinx.coroutines.launch
import net.fabricmc.fabric.api.client.command.v2.ClientCommandManager
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource
import net.minecraft.text.Text
import org.k1llm3sixy.mistral.Mistral
import org.k1llm3sixy.mistral.service.IMistralService
import org.k1llm3sixy.mistral.ui.showError
import org.k1llm3sixy.mistral.ui.showSuccess

class LinkCommand(private val service: IMistralService) : ICommand {
    override fun build(): LiteralArgumentBuilder<FabricClientCommandSource> {
        return ClientCommandManager.literal("link").then(
            ClientCommandManager.argument("код", IntegerArgumentType.integer()).executes { execute(it) })
    }

    private fun execute(ctx: CommandContext<FabricClientCommandSource>): Int {
        val client = ctx.source.client
        val toastManager = client.toastManager
        val player = ctx.source.player
        val code = IntegerArgumentType.getInteger(ctx, "код")

        Mistral.scope.launch {
            client.execute {
                ctx.source.sendFeedback(Text.literal("§e⏳ Проверка кода §f«$code»...§r"))
            }

            val result = service.sendLink(code, player.uuid.toString())

            client.execute {
                result
                    .onSuccess {
                        toastManager.showSuccess(client, "Аккаунт успешно привязан к Discord!")
                    }
                    .onFailure {
                        toastManager.showError(client, "Не удалось привязать аккаунт. Проверьте логи")
                    }
            }
        }

        return 1
    }

}