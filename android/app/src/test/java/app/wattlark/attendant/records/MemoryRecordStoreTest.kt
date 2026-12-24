package app.wattlark.attendant.records

import app.wattlark.attendant.RecordStoreRules

class MemoryRecordStoreTest : RecordStoreRules() {
    private val disk = MemoryRecordStore.Disk()

    override fun open(): RecordStore = MemoryRecordStore(disk)

    override fun fill() {
        disk.full = true
    }
}
