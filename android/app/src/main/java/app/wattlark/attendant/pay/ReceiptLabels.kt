package app.wattlark.attendant.pay

/** The words that receipts of any app print beside or above what they say. A receipt with other words is one more word here. */
internal object ReceiptLabels {
    private const val NUMBER = """(?:no|number|id|code)\b\.?"""
    private const val REFERENCE = """ref(?:erence)?\b\.?(?:\s*$NUMBER)?"""

    /** The words other than `ref` say what else they may stand for, such as a date. */
    val REFERENCE_NUMBER = Regex("""\b(?:$REFERENCE|(?:trace|transaction|confirmation)\s*$NUMBER)""", RegexOption.IGNORE_CASE)
    val INSTAPAY_NUMBER = Regex("""\binstapay\s+(?:$REFERENCE|(?:trace|transaction|invoice)\s*$NUMBER)""", RegexOption.IGNORE_CASE)

    val AMOUNT = anywhere("amount")
    val FEE = anywhere("fee", "service charge")
    /** Beside these stands money that is not what was paid. */
    val OTHER_MONEY = anywhere("total", "fee", "charge", "balance")
    val TOTAL = anywhere("total")

    val TIME = atStart("time")

    private const val ACCOUNT_NUMBER = """(?:account|acct|mobile|phone)\.?\s*(?:no|number)\b\.?"""
    private const val NAME = """(?:account\s+)?name"""
    val PAID_TO = side("(?:sent |paid |pay |send |transfer |transferred |credit |deposit |sent money |transfer money )?to", "to account", "recipient", "receiver", "beneficiary", "payee", "destination account")
    val PAID_FROM = side("(?:sent |paid |pay |transfer |transferred |debit )?from", "from account", "sender", "source", "source account")
    val ACCOUNT = atStart(ACCOUNT_NUMBER)
    val ACCOUNT_NAME = atStart(NAME)
    /** Below whom the money went to. */
    val SENT_BY_WAY_OF = atStart("sent via")
    val MONEY_RECEIVED = anywhere("received money", "money received", "you received", "you have received", "received from")

    /** Written in capitals like a name, but none. */
    val NOT_A_NAME = anywhere("bank", "instapay", "pesonet", "savings", "account", "wallet", "via", "transfer", "payment", "money", "transaction", "receipt", "success", "successful", "successfully", "completed", "today", "date")

    val FAILED = anywhere("failed", "unsuccessful", "not successful", "declined", "rejected", "cancelled")
    val PROCESSING = anywhere("processing", "being processed", "pending", "in progress")
    val COMPLETE = anywhere("successful", "successfully", "success", "completed", "complete", "payment sent", "money sent")

    private fun anywhere(vararg words: String) = Regex("""\b(?:${any(words)})\b""", RegexOption.IGNORE_CASE)

    private fun atStart(vararg words: String) = Regex("""^\W*(?:${any(words)})(?!\w)""", RegexOption.IGNORE_CASE)

    /** Alone, or before a name or a number: "To view this receipt" is neither. */
    private fun side(vararg words: String) =
        Regex("""^\W*(?i:(?:${any(words)})(?:\s+(?:$ACCOUNT_NUMBER|$NAME))?)(?=\s*$|\s*:|\s+[\p{Lu}\d*+(])""")

    private fun any(words: Array<out String>) = words.joinToString("|") { it.replace(" ", """\s+""") }
}
