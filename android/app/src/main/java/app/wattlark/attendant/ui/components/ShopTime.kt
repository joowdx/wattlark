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
