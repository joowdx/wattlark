package app.wattlark.attendant.pay

import java.time.DateTimeException
import java.time.LocalDate
import java.time.LocalTime

/** The day of a receipt, and its time when that is sure too. */
internal data class ReadDate(val day: LocalDate, val time: LocalTime?)

internal object ReceiptDate {
    /** Null when a receipt has no date, more than one, or one that can be read in two ways. */
    fun of(lines: List<TextLine>): ReadDate? {
        val printed = lines.flatMap { line -> datesIn(line.text).map { Printed(line, it.first, it.second) } }
        val day = printed.map { it.days }.reduceOrNull { all, next -> all intersect next }?.singleOrNull() ?: return null
        val times = printed.flatMap { it.times(lines) }.ifEmpty {
            lines.mapNotNull { line -> ReceiptLabels.TIME.find(line.text)?.let { line.valueAfter(it, lines, ::timeIn)?.value } }
        }
        return ReadDate(day, times.distinct().singleOrNull())
    }

    /** A date in [line], with each day that it can stand for. */
    private class Printed(val line: TextLine, val words: MatchResult, val days: Set<LocalDate>) {
        /** Beside or below the date: a clock in a corner of the screen says something else. */
        fun times(lines: List<TextLine>): List<LocalTime> = listOfNotNull(
            line.valueAfter(words, lines, ::timeIn)?.value ?: timeIn(line.text.take(words.range.first)),
        )
    }

    private fun datesIn(text: String): List<Pair<MatchResult, Set<LocalDate>>> =
        FORMS.flatMap { (form, read) -> form.findAll(text).map { it to read(it.groupValues.drop(1)) } }.filter { it.second.isNotEmpty() }

    private fun day(year: String, month: Int, day: String): LocalDate? = try {
        LocalDate.of(if (year.length == 2) 2000 + year.toInt() else year.toInt(), month, day.toInt())
    } catch (_: DateTimeException) {
        null
    }

    private fun month(name: String) = MONTHS.indexOf(name.take(3).lowercase()) + 1

    /** Without AM or PM only a time that can be no other one. */
    private fun timeIn(text: String): LocalTime? {
        val (hours, minutes, seconds, half) = (TIME.findAll(text).singleOrNull() ?: return null).destructured
        val hour = hours.toInt()
        val isSure = if (half.isEmpty()) hour !in 1..12 || (hours.length == 2 && seconds.isNotEmpty()) else hour in 1..12
        val ofDay = if (half.isEmpty()) hour else hour % 12 + if (half.equals("p", ignoreCase = true)) 12 else 0
        return if (isSure && ofDay < 24 && minutes.toInt() < 60) LocalTime.of(ofDay, minutes.toInt()) else null
    }

    private val MONTHS = listOf("jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec")
    private const val MONTH_NAME =
        """(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)"""
    val MONTH = Regex("""(?<!\p{L})$MONTH_NAME(?!\p{L})""", RegexOption.IGNORE_CASE)

    private const val STARTS = """(?<![\p{L}\d/.-])"""
    private const val ENDS = """(?![\p{L}\d]|[/.-]\d)"""
    private val TIME = Regex("""(?<![\p{L}\d:.])(\d{1,2}):(\d{2})(?::(\d{2}))?(?:\s*([ap])\.?\s?m\b\.?)?(?![\p{L}\d:])""", RegexOption.IGNORE_CASE)

    private val FORMS: List<Pair<Regex, (List<String>) -> Set<LocalDate>>> = listOf(
        Regex("""$STARTS$MONTH_NAME\.?\s*(\d{1,2})(?:,\s*|\s+)(\d{4})$ENDS""", RegexOption.IGNORE_CASE) to
            { (month, day, year) -> setOfNotNull(day(year, month(month), day)) },
        Regex("""$STARTS(\d{1,2})[\s-]*$MONTH_NAME\.?,?[\s-]*(\d{4})$ENDS""", RegexOption.IGNORE_CASE) to
            { (day, month, year) -> setOfNotNull(day(year, month(month), day)) },
        Regex("""$STARTS(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})$ENDS""") to
            { (year, month, day) -> setOfNotNull(day(year, month.toInt(), day)) },
        Regex("""$STARTS(\d{1,2})[-/.](\d{1,2})[-/.](\d{4})$ENDS""") to
            { (one, two, year) -> setOfNotNull(day(year, one.toInt(), two), day(year, two.toInt(), one)) },
        Regex("""$STARTS(\d{2})[-/.](\d{2})[-/.](\d{2})$ENDS""") to
            { (one, two, three) -> setOfNotNull(day(three, one.toInt(), two), day(three, two.toInt(), one), day(one, two.toInt(), three)) },
    )
}
