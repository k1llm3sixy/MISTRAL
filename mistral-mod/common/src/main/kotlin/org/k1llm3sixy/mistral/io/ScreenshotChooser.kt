package org.k1llm3sixy.mistral.io

class ScreenshotChooser : BaseFileChooser(
    "Выберите фото",
    listOf("png", "jpg", "jpeg", "tga"),
    "Фото"
)