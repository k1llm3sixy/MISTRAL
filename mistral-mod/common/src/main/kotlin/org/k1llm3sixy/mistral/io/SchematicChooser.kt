package org.k1llm3sixy.mistral.io

class SchematicChooser : BaseFileChooser(
    "Выберите файл схематики",
    listOf("*.litematic"),
    "Файл схематики (.litematic)"
)