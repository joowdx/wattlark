//! What a history entry is about and what happened to it.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEntity {
    Shop,
    Machine,
    Account,
    Device,
    Assignment,
    User,
    Profile,
    Item,
    Shift,
    Sale,
    Void,
    /// A shop's Android phone (spec 010); `Device` is a metering plug.
    Phone,
    Stock,
    /// What a phone sent after waiting (spec 013); only a held one has entries of its own.
    PhoneRecord,
    PaymentMethod,
    /// What a sale of a wash, a dry or a tracked service made (specs 014, 021).
    Order,
    QueueEntry,
    /// A payment of a sale to be paid later.
    Payment,
    PaymentUndo,
    /// A photo of an order that was changed after the sale (spec 021).
    ServicePhoto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Create,
    Update,
    Enable,
    Disable,
    SetPassword,
    Assign,
    Unassign,
    StatusChange,
    AddressChange,
    SetPrice,
    /// What is in a package from then on (spec 018).
    SetParts,
    Open,
    Close,
    Record,
    Request,
    Approve,
    Reject,
    Enrol,
    Revoke,
    StockIn,
    WriteOff,
    Count,
    Reverse,
    Opening,
    Hold,
    Accept,
    Refuse,
    Delete,
    /// Written once for each thing that a rebuild brought from the data before (spec 017).
    CarryOver,
}
