package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.context.CommandContext
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource
import net.minecraft.network.chat.Component

fun CommandContext<out FabricClientCommandSource>.feedback(message: String) {
    this.source.sendFeedback(Component.literal("§5[ §d✦ Мистраль ✦ §5] $message"))
}

fun CommandContext<out FabricClientCommandSource>.error(message: String) {
    this.source.sendError(Component.literal("§5[ §d✦ Мистраль ✦ §5] $message"))
}