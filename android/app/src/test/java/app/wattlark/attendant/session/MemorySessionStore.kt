package app.wattlark.attendant.session

class MemorySessionStore(@Volatile var kept: SessionState.Active? = null) : SessionStore {
    override suspend fun session() = kept

    override suspend fun keepSession(session: SessionState.Active?) {
        kept = session
    }
}
