package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.builder.LiteralArgumentBuilder
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource

interface ICommand {
    fun build(): LiteralArgumentBuilder<FabricClientCommandSource>
}