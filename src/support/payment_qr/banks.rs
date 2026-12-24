//! Names to suggest for a method, by the bank's identification code. No rule uses this table: the
//! owner can change every name, and a bank that is not here only has no suggestion (015 FR-003).

/// The identification code without its branch part, and what people call the bank.
const NAMES: [(&str, &str); 13] = [
    ("BNORPHMM", "BDO"),
    ("BOPIPHMM", "BPI"),
    ("CHBKPHMM", "Chinabank"),
    ("DBPHPHMM", "DBP"),
    ("EWBCPHMM", "EastWest"),
    ("GOTYPHM2", "GoTyme"),
    ("GXCHPHM2", "GCash"),
    ("PAPHPHM1", "Maya"),
    ("PNBMPHMM", "PNB"),
    ("RCBCPHMM", "RCBC"),
    ("SETCPHMM", "Security Bank"),
    ("TLBPPHMM", "Landbank"),
    ("UBPHPHMM", "UnionBank"),
];

pub fn suggested_name(bank_id: &str) -> Option<&'static str> {
    let office = bank_id.get(..8)?;
    NAMES
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(office))
        .map(|(_, name)| *name)
}
