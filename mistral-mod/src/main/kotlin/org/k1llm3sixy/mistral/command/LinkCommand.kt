package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.arguments.IntegerArgumentType
import com.mojang.brigadier.builder.LiteralArgumentBuilder
import com.mojang.brigadier.context.CommandContext
import kotlinx.coroutines.launch
import net.fabricmc.fabric.api.client.command.v2.ClientCommands
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource
import org.k1llm3sixy.mistral.Mistral
import org.k1llm3sixy.mistral.service.IMistralService

class LinkCommand(private val service: IMistralService) : ICommand {
    override fun build(): LiteralArgumentBuilder<FabricClientCommandSource> {
        return ClientCommands.literal("link").then(
            ClientCommands.argument("код", IntegerArgumentType.integer()).executes { execute(it) })
    }

    private fun execute(ctx: CommandContext<FabricClientCommandSource>): Int {
        val client = ctx.source.client
        val player = ctx.source.player
        val code = IntegerArgumentType.getInteger(ctx, "код")

        Mistral.scope.launch {
            client.execute {
                ctx.feedback("§e⏳ Проверка кода §f«$code»...§r")
            }

            val result = service.sendLink(code, player.uuid.toString())

            client.execute {
                result
                    .onSuccess {
                        ctx.feedback("§fАккаунт успешно привязан к Discord!")
                    }
                    .onFailure {
                        ctx.error("Не удалось привязать аккаунт. Проверьте логи")
                    }
            }
        }

        return 1
    }

}