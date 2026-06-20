package org.k1llm3sixy.mistral.io

import java.io.File

interface IFileChooser {
    fun open(): File?
}