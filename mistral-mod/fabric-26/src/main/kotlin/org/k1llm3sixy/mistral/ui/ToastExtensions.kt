package org.k1llm3sixy.mistral.ui

import net.minecraft.client.Minecraft
import net.minecraft.client.gui.components.toasts.SystemToast
import net.minecraft.client.gui.components.toasts.ToastManager
import net.minecraft.network.chat.Component

fun ToastManager.showSuccess(client: Minecraft, description: String) {
    this.addToast(
        SystemToast.multiline(
            client,
            SystemToast.SystemToastId.PERIODIC_NOTIFICATION,
            Component.literal("[Мистраль]"),
            Component.literal(description)
        )
    )
}

fun ToastManager.showError(client: Minecraft, description: String) {
    this.addToast(
        SystemToast.multiline(
            client,
            SystemToast.SystemToastId.PACK_LOAD_FAILURE,
            Component.literal("[Мистраль]"),
            Component.literal(description)
        )
    )
}