package org.k1llm3sixy.mistral.gui

import net.minecraft.client.gui.DrawContext
import net.minecraft.client.gui.screen.Screen
import net.minecraft.client.gui.tooltip.Tooltip
import net.minecraft.client.gui.widget.ButtonWidget
import net.minecraft.client.gui.widget.TextFieldWidget
import net.minecraft.text.Text

class ScreenshotDescriptionScreen(
    private val parent: Screen?,
    private val callback: (String) -> Unit,
) : Screen(Text.literal("Описание скриншота")) {
    private lateinit var textField: TextFieldWidget
    private lateinit var button: ButtonWidget

    override fun init() {
        super.init()

        textField = TextFieldWidget(
            textRenderer,
            width / 2 - 100,
            height / 2 - 20,
            200,
            20,
            Text.literal("Введите текст...")
        )
        textField.setMaxLength(255)
        textField.setTooltip(Tooltip.of(Text.literal("Введите описание к фото (необязательно)")))
        addDrawableChild(textField)

        button = ButtonWidget.builder(
            Text.literal("Отправить")
        ) {
            callback(textField.text)
            client?.setScreen(parent)
        }.dimensions(width / 2 - 50, height / 2 + 10, 100, 20).build()

        addDrawableChild(button)
    }

    override fun render(drawContext: DrawContext?, i: Int, j: Int, f: Float) {
        super.render(drawContext, i, j, f)
    }
}