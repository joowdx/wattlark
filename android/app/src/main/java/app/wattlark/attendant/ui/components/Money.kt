package app.wattlark.attendant.ui.components

import java.math.BigDecimal
import java.text.NumberFormat
import java.util.Currency
import java.util.Locale

/** Minor units in the shop's currency from `GET /me`, for example "₱ 245.00". A line never breaks inside it. */
fun formatMoney(minor: Long, currency: String, locale: Locale = Locale.getDefault()): String {
    val known = runCatching { Currency.getInstance(currency) }.getOrNull()
    val digits = known?.defaultFractionDigits?.takeIf { it >= 0 } ?: 2
    val number = NumberFormat.getNumberInstance(locale).apply {
        minimumFractionDigits = digits
        maximumFractionDigits = digits
    }
    return "${currencySymbol(currency, locale)}\u00A0${number.format(BigDecimal.valueOf(minor, digits))}"
}

fun currencySymbol(currency: String, locale: Locale = Locale.getDefault()): String =
    runCatching { Currency.getInstance(currency).getSymbol(locale) }.getOrDefault(currency)

/** A typed amount such as "500" or "1,500.50" as minor units; null when it is not an amount. */
fun parseMoney(text: String, currency: String): Long? {
    val digits = runCatching { Currency.getInstance(currency).defaultFractionDigits }.getOrNull()?.takeIf { it >= 0 } ?: 2
    val plain = text.trim().replace(",", "")
    if (plain.isEmpty()) return null
    return runCatching { BigDecimal(plain).movePointRight(digits).longValueExact() }.getOrNull()?.takeIf { it >= 0 }
}
