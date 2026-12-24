import type { Money, SalePayment, WriteOffReason } from '.';

// What a tablet sent that waits for the owner (013 contracts/owner-web.md `held-records`), from
// src/http/resources/held_records.rs.

export type RecordKind =
    'shift_open' | 'shift_close' | 'sale' | 'void_request' | 'stock';

export type HeldReason =
    | 'made_after_revoke'
    | 'made_after_disable'
    | 'unknown_sign_in'
    | 'reference_used'
    | 'unknown_price'
    | 'shift_already_closed'
    | 'void_live'
    | 'waits_for_held'
    | 'unreadable'
    | 'cannot_store';

/** A stored sale and the page it is on: its shift's, or that day's owner sales. */
export type SaleRef = {
    ts_ms: number;
    total: Money;
    shift_id: string | null;
    date: string;
};

export type HeldContent =
    | { type: 'shift_open'; opening_float: Money }
    | { type: 'shift_close'; counted: Money }
    | (SalePayment & {
          type: 'sale';
          /** The stored sale, once accepted. */
          sale_id: string | null;
          /** The number and the name on the bag of a wash or a dry. */
          order_number: number | null;
          name: string | null;
          total: Money;
          lines: {
              name: string;
              quantity: number;
              unit_price: Money;
          }[];
      })
    /** `sale` is null while the sale itself is held. */
    | { type: 'void_request'; reason: string; sale: SaleRef | null }
    | {
          type: 'stock';
          kind: 'stock_in' | 'write_off' | 'count';
          lines: {
              name: string;
              quantity: number | null;
              counted: number | null;
              reason: WriteOffReason | null;
              note: string | null;
          }[];
      };

export type HeldRecordRow = {
    id: string;
    kind: RecordKind | null;
    reason: HeldReason | null;
    /** Null when it names nobody of this shop. */
    attendant: string | null;
    device: string;
    made_ms: number;
    time_certain: boolean;
    arrived_ms: number;
    /** Null when the server cannot read it; then `raw` is what arrived. */
    content: HeldContent | null;
    raw: string | null;
    /** The live sale that has its reference. */
    clash: SaleRef | null;
    wrong_price: { item: string; price: Money } | null;
    belongs_to: { id: string; kind: RecordKind | null } | null;
    /** How many undecided records belong to it. */
    waiting: number;
    decision: {
        outcome: 'accept' | 'refuse';
        reason: string;
        by: string;
        ts_ms: number;
    } | null;
};
