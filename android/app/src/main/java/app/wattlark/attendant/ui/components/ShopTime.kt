package app.wattlark.attendant.ui.components

import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

/** Server epoch ms in the shop's time zone (from `GET /me`), as a time of day or a date and time. */
fun formatShopTime(ms: Long, timeZone: String, withDate: Boolean = false): String {
    val format = if (withDate) DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT) else DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT)
    return format.format(shopTime(ms, timeZone))
}

/** A time of day, with the date when that is not the day of [nowMs]. */
fun formatShopTimeSince(ms: Long, nowMs: Long, timeZone: String): String =
    formatShopTime(ms, timeZone, withDate = shopDay(ms, timeZone) != shopDay(nowMs, timeZone))

/** The day that it is in the shop at [ms]. */
fun shopDay(ms: Long, timeZone: String): LocalDate = shopTime(ms, timeZone).toLocalDate()

fun formatShopDay(day: LocalDate): String = DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM).format(day)

internal fun shopTime(ms: Long, timeZone: String) =
    Instant.ofEpochMilli(ms).atZone(runCatching { ZoneId.of(timeZone) }.getOrDefault(ZoneId.systemDefault()))
