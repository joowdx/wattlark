package app.wattlark.attendant.ui.components

import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

/** Server epoch ms in the shop's time zone (from `GET /me`), as a time of day or a date and time. */
fun formatShopTime(ms: Long, timeZone: String, withDate: Boolean = false): String {
    val zone = runCatching { ZoneId.of(timeZone) }.getOrDefault(ZoneId.systemDefault())
    val format = if (withDate) DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT) else DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT)
    return format.format(Instant.ofEpochMilli(ms).atZone(zone))
}

/** A time of day, with the date when that is not the day of [nowMs]. */
fun formatShopTimeSince(ms: Long, nowMs: Long, timeZone: String): String {
    val zone = runCatching { ZoneId.of(timeZone) }.getOrDefault(ZoneId.systemDefault())
    val (day, today) = listOf(ms, nowMs).map { Instant.ofEpochMilli(it).atZone(zone).toLocalDate() }
    return formatShopTime(ms, timeZone, withDate = day != today)
}
