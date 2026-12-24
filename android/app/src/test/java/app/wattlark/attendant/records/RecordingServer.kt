package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.RecordOutcome
import app.wattlark.attendant.api.RecordRequest
import app.wattlark.attendant.api.RecordResult
import app.wattlark.attendant.api.RecordsAnswer
import app.wattlark.attendant.api.RecordsRequest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue

/** A server that keeps the rules of contracts/device-records.md for one tablet. */
class RecordingServer(private val decide: (RecordRequest) -> RecordOutcome = { RecordOutcome.Stored }) {
    /** Stored or held, in the order received. */
    val records = mutableListOf<RecordRequest>()
    private val results = mutableMapOf<String, RecordResult>()

    /** Fails before the record at [failsAt], as a server that stops partway. */
    fun answer(request: RecordsRequest, failsAt: Int = Int.MAX_VALUE): ApiResult<RecordsAnswer> {
        assertTrue("1 to 50 records, not ${request.records.size}", request.records.size in 1..50)
        assertEquals("in rising order", request.records.sortedBy { it.seq }, request.records)
        if (request.attended) assertEquals(1, request.records.size)
        if (failsAt == 0) return ApiResult.Refused(500, ErrorCode.Unknown, "Server Error")
        val answers = request.records.take(failsAt).map { results[it.key] ?: receive(it, request.attended) }
        return ApiResult.Ok(RecordsAnswer(answers, through = records.maxOfOrNull { it.seq } ?: 0))
    }

    private fun receive(record: RecordRequest, attended: Boolean): RecordResult {
        val outcome = decide(record).let { if (it == RecordOutcome.Refused && !attended) RecordOutcome.Held else it }
        val result = RecordResult(record.seq, record.key, outcome, body(outcome))
        if (outcome != RecordOutcome.Refused) {
            records += record
            results[record.key] = result
        }
        return result
    }

    private fun body(outcome: RecordOutcome): JsonObject = buildJsonObject {
        when (outcome) {
            RecordOutcome.Stored -> Unit
            RecordOutcome.Held -> put("reason", "cannot_store")
            RecordOutcome.Refused -> put("code", "price_changed")
        }
    }
}
