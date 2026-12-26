package app.wattlark.attendant.ui.pay

import android.text.format.DateFormat
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.ReceiptStanding
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.pay.CheckedPayment
import app.wattlark.attendant.pay.ReceiptCheck
import app.wattlark.attendant.pay.ReceiptDoubt
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.components.shopTime
import app.wattlark.attendant.ui.sale.TakenReceipt
import java.time.LocalDate
import java.time.LocalTime
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.Locale

/** One thing that was read from a receipt, such as "Date" and "Dec 27, 10:32 AM". */
data class ReceiptFact(val label: String, val value: String)

/** Only what was read; the reference has its own field (026 contracts/app-ui.md). */
@Composable
fun TakenReceipt.facts(shop: Shop): List<ReceiptFact> {
    val payee = listOfNotNull(
        details.account?.let { account -> endOf(account)?.let { stringResource(R.string.pay_ends_in, it) } ?: account },
        details.accountName,
    )
    return listOfNotNull(
        read.amountMinor?.let { ReceiptFact(stringResource(R.string.pay_read_amount), formatMoney(it, shop.currency)) },
        details.day?.let { ReceiptFact(stringResource(R.string.pay_read_date), printedDate(LocalDate.parse(it), details.time?.let(LocalTime::parse), shop)) },
        details.instapay?.let { ReceiptFact(stringResource(R.string.pay_read_instapay), it) },
        payee.takeIf { it.isNotEmpty() }?.let { ReceiptFact(stringResource(R.string.pay_read_paid_to), it.joinToString(", ")) },
    )
}

/** What does not fit the payment of [totalMinor] by [method], one sentence each, the most important first. */
@Composable
fun TakenReceipt.doubts(totalMinor: Long, method: PaymentMethod, shop: Shop): List<String> {
    val payment = CheckedPayment(
        totalMinor,
        method.account,
        background?.taken?.takeIf { it.certain }?.let { shopTime(it.ms, shop.timeZone).toLocalDateTime() },
        background?.sameInstaPay?.madeMs,
    )
    return ReceiptCheck.doubts(read, payment).map { textOf(it, totalMinor, method, shop) }
}

@Composable
private fun TakenReceipt.textOf(doubt: ReceiptDoubt, totalMinor: Long, method: PaymentMethod, shop: Shop): String = when (doubt) {
    is ReceiptDoubt.State -> stringResource(if (doubt.standing == ReceiptStanding.Failed) R.string.pay_receipt_failed else R.string.pay_receipt_processing)
    is ReceiptDoubt.Amount -> stringResource(R.string.pay_other_amount, formatMoney(doubt.readMinor, shop.currency), formatMoney(totalMinor, shop.currency))
    is ReceiptDoubt.Account -> {
        val own = method.account.orEmpty()
        val end = endOf(doubt.account)?.takeIf { it != endOf(own) }
        if (end != null) stringResource(R.string.pay_other_account, end, method.name, own) else stringResource(R.string.pay_other_account_full, doubt.account, method.name, own)
    }
    is ReceiptDoubt.SameInstaPay -> stringResource(R.string.pay_same_instapay, formatShopTimeSince(doubt.madeMs, background?.taken?.ms ?: doubt.madeMs, shop.timeZone))
    is ReceiptDoubt.Date -> stringResource(R.string.pay_other_date, printedDate(doubt.day, doubt.time, shop))
}

/** Null when the end is hidden. */
private fun endOf(account: String): String? = account.substringAfterLast('*').filter(Char::isDigit).takeLast(SHOWN_DIGITS).ifEmpty { null }

/** With the year only when it is not that of now. */
private fun TakenReceipt.printedDate(day: LocalDate, time: LocalTime?, shop: Shop): String {
    val isThisYear = background?.let { shopTime(it.taken.ms, shop.timeZone).year } == day.year
    val pattern = DateFormat.getBestDateTimePattern(Locale.getDefault(), if (isThisYear) "MMMd" else "yMMMd")
    return listOfNotNull(
        DateTimeFormatter.ofPattern(pattern).format(day),
        time?.let { DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT).format(it) },
    ).joinToString(", ")
}

private const val SHOWN_DIGITS = 4
