import type {
    Money,
    NoPhoto,
    OrderRow,
    OrderStep,
    SaleAddOn,
    SalePart,
    SalePayment,
    WriteOffReason,
} from '.';

// What a tablet sent that waits for the owner (013 contracts/owner-web.md `held-records`), from
// src/http/resources/held_records.rs.

export type RecordKind =
    | 'shift_open'
    | 'shift_close'
    | 'sale'
    | 'void_request'
    | 'stock'
    | 'queue'
    | 'payment'
    | 'payment_undo'
    | 'photos';

export type HeldReason =
    | 'made_after_revoke'
    | 'made_after_disable'
    | 'unknown_sign_in'
    | 'reference_used'
    | 'unknown_price'
    | 'unknown_parts'
    | 'shift_already_closed'
    | 'void_live'
    | 'not_paid'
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

/** What a line or a part has of the photos it asked for; they come after the decision (021). */
export type HeldPhotos = {
    photos: number;
    no_photo: NoPhoto | null;
    /** One was required, and nothing says why there is none. */
    photo_missing: boolean;
};

/** The order a record is about, by what is on its bag. */
export type HeldOrder = Pick<OrderRow, 'id' | 'number' | 'name'>;

export type HeldAddOn = Pick<
    SaleAddOn,
    'piece' | 'item_id' | 'item_name' | 'quantity' | 'unit_price'
>;

export type HeldStep = Pick<
    OrderStep,
    'step' | 'run' | 'machine' | 'step_name' | 'reason'
>;

export type HeldContent =
    | { type: 'shift_open'; opening_float: Money }
    | { type: 'shift_close'; counted: Money }
    | (SalePayment & {
          type: 'sale';
          /** The stored sale, once accepted. */
          sale_id: string | null;
          /** The number and the name on the bag of an order. */
          order_number: number | null;
          name: string | null;
          /** One was required, and the tablet sent none. */
          name_missing: boolean;
          total: Money;
          lines: (HeldPhotos & {
              name: string;
              quantity: number;
              unit_price: Money;
              /** What was in one package; empty for any other item. */
              parts: (HeldPhotos &
                  Pick<SalePart, 'item_id' | 'item_name' | 'quantity'>)[];
              /** What was taken with its single items (024). */
              add_ons: HeldAddOn[];
          })[];
          /** The order it added to; null while that one is held too, and for any other sale. */
          adds_to: HeldOrder | null;
          /** In place of lines when it added to an order. */
          add_ons: (HeldAddOn & {
              /** The item it was taken with; null while that is not known. */
              with: string | null;
          })[];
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
      }
    /** `order` is null while the sale that makes it is held. */
    | {
          type: 'queue';
          order: HeldOrder | null;
          /** The name that the record gives the order. */
          name: string | null;
          steps: HeldStep[];
      }
    | (SalePayment & {
          type: 'payment';
          /** The stored payment, once accepted. */
          payment_id: string | null;
          order: HeldOrder | null;
          amount: Money;
      })
    /** `amount` is null while the payment itself is held. */
    | {
          type: 'payment_undo';
          reason: string;
          order: HeldOrder | null;
          amount: Money | null;
      }
    /** `item` is null when nothing in the sale is what it names. */
    | {
          type: 'photos';
          order: HeldOrder | null;
          change: PhotoChange;
          item: string | null;
          /** What the order as it is now refuses it for, when that is known. */
          why?:
              | 'photos_locked'
              | 'photo_changed'
              | 'photos_full'
              | 'photo_needed'
              | 'sale_voided'
              | null;
          /** The work has started, so it cannot be accepted now. */
          undo_first?: boolean;
      };

export type PhotoChange = 'added' | 'replaced' | 'removed';

export type WrongParts = {
    item: string;
    /** A package had other parts, it was not sold on its own, not offered as an add-on, or its item has variants now or was deleted. */
    why: 'parts' | 'alone' | 'offer' | 'variants' | 'deleted';
    /** The item that an add-on was taken with. */
    taken_with: string | null;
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
    /** The first item in it that never was sold so. */
    wrong_parts: WrongParts | null;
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
