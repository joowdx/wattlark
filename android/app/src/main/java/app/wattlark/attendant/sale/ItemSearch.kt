package app.wattlark.attendant.sale

import app.wattlark.attendant.api.CatalogueItem

// The search of Sell (025 R10). The owner's Counter finds the same, and both are tested over
// tests/fixtures/item_search.json.

private val Word = Regex("""[\p{L}\p{M}\p{N}]+""")

/** Of a name or of what was typed: letters and numbers, in small letters. */
private fun wordsOf(text: String): List<String> = Word.findAll(text.lowercase()).map { it.value }.toList()

/** Those that have, for every word [typed], a word that starts with it. Null when no word was typed, which is no search. */
fun List<CatalogueItem>.named(typed: String): List<CatalogueItem>? {
    val wanted = wordsOf(typed).ifEmpty { return null }
    return filter { item ->
        val words = wordsOf(item.name)
        wanted.all { start -> words.any { it.startsWith(start) } }
    }
}
