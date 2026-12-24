package app.wattlark.attendant.ui.lock

import app.wattlark.attendant.lock.PIN_LENGTH

/** The digits typed so far. Screens get only their [count]. */
internal class TypedPin {
    private var digits = ""

    val count: Int get() = digits.length

    /** The whole PIN after its last digit, and then nothing is typed any more. */
    fun add(digit: Int): String? {
        digits += digit
        return digits.takeIf { it.length == PIN_LENGTH }?.also { digits = "" }
    }

    fun delete() {
        digits = digits.dropLast(1)
    }
}

sealed interface PinProblem {
    data object NotTheSame : PinProblem

    /** At 0 [left] only the password opens the app. */
    data class Wrong(val left: Int) : PinProblem

    /** Signed in, but the app closed before a PIN was chosen: only the password opens it. */
    data object NoPin : PinProblem
    data object TabletFull : PinProblem
}
