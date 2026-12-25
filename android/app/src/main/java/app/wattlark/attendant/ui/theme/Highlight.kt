package app.wattlark.attendant.ui.theme

import androidx.compose.ui.graphics.Color

/** The attendant's choice of colour for buttons and selections. It never means warning or problem. */
enum class Highlight(val word: String, val fill: Color, val onFill: Color) {
    Green("green", Color(0xFF4ADE80), Color(0xFF04210F)),
    Amber("amber", Color(0xFFFFC247), Color(0xFF1A1200)),
    Sky("sky", Color(0xFF38CDF7), Color(0xFF03202B)),
    ;

    companion object {
        /** A missing or unknown word is green (AS8-2). */
        fun of(word: String?): Highlight = entries.firstOrNull { it.word == word } ?: Green
    }
}
