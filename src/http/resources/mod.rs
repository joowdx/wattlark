//! Models shaped for the 001 JSON API and the Inertia pages.

mod accounts;
mod app_orders;
mod app_payments;
mod app_sales;
mod app_shapes;
mod audit_entries;
mod banners;
mod catalogue;
mod counters;
mod cycles;
mod event_rows;
mod frame;
mod held_contents;
mod held_orders;
mod held_records;
mod held_sales;
mod history;
mod item_totals;
pub mod labels;
mod later_payments;
mod live_events;
mod machine_orders;
mod machine_readings;
mod machines;
mod marked_steps;
mod method_sales;
mod money;
mod no_shift_rows;
mod order_pages;
mod orders;
mod payment_methods;
mod phones;
mod plug_pages;
mod plugs;
mod queue_checks;
mod readings;
mod readings_window;
mod reconciliations;
mod sale_lines;
mod sale_payments;
mod sales;
mod service_photos;
mod shifts;
mod shop_icons;
mod shop_statuses;
mod shops;
mod sold_items;
mod sold_loads;
mod status_pages;
mod stock;
mod system;
mod till;
mod timeline_entries;
mod unpaid_orders;
mod users;
mod void_requests;

pub use accounts::AccountResource;
pub use app_orders::{AppOrder, AppQueue, AppReader, AppReleasedOrders};
pub use app_payments::{AppOrdersMoney, AppPayment, AppPaymentUndo, AppUnpaid};
pub use app_sales::{AppCatalogue, AppClosing, AppMachineStates, AppSale, AppShiftSales};
pub use app_shapes::{AppMe, AppShift, AppShop, AppVoidRequest, Named};
pub use audit_entries::AuditEntryResource;
pub use banners::{Banner, ShopChoice};
pub use catalogue::{CatalogueRow, PartResource, PictureChoices};
pub use counters::{CounterItem, CounterMethod};
pub use cycles::{CycleHistory, CycleView, HISTORY_DAYS, cycles_today};
pub use event_rows::EventRow;
pub use frame::Frame;
pub use held_records::HeldRecordRow;
pub use history::HistoryRow;
pub use item_totals::ItemTotalRow;
pub use labels::Labels;
pub use later_payments::{EarlierPayment, PaymentInfo, PaymentState};
pub use live_events::{LiveEvent, LiveReading, LiveState};
pub use machine_orders::{MachineLoad, MachineStay};
pub use machine_readings::MachineReadingsPage;
pub use machines::{MachineResource, ProfileOption};
pub use marked_steps::MarkedStep;
pub use method_sales::MethodSaleResource;
pub use money::MoneyResource;
pub use no_shift_rows::NoShiftRow;
pub use order_pages::OrderPage;
pub use orders::{OrderRow, QueuePage};
pub use payment_methods::{
    AppMethodTotal, AppPaymentMethods, CodeReading, MethodRef, MethodTotalResource,
    PaymentMethodRow,
};
pub use phones::{EnrolmentShown, OfflineDevice, PhoneRow};
pub use plug_pages::{FoundRow, PlugRow, ScanResult};
pub use plugs::PlugResource;
pub use queue_checks::CheckRow;
pub use readings::{ReadingMinuteResource, ReadingResource};
pub use readings_window::{
    Asked, LATE_MS, MAX_MS, MIN_MS, ReadingWindow, WindowLimits, WindowLinks,
};
pub use reconciliations::{
    AttendantOption, PeriodResource, ReconciliationPage, RowResource, StretchResource,
    TogetherResource,
};
pub use sale_lines::{AppSaleLine, AppSalePart, SaleLineResource, SalePartResource};
pub use sale_payments::SalePaymentResource;
pub use sales::{OrderRef, SaleResource, VoidInfo};
pub use service_photos::ServicePhotoResource;
pub use shifts::ShiftSummary;
pub use shop_icons::{AppShopIcon, ShopIconResource, SignInShop};
pub use shop_statuses::{ShopStatusResource, StatusState};
pub use shops::ShopResource;
pub use sold_loads::SoldLoads;
pub use status_pages::{StatusDevice, StatusMachine, StatusPage};
pub use stock::{StockEntryResource, StockRow, StockSubmission};
pub use system::{StorageSummary, VerifyResult};
pub use till::Till;
pub use timeline_entries::TimelineEntryResource;
pub use unpaid_orders::UnpaidRow;
pub use users::{AttendantRow, SessionResource, UserResource};
pub use void_requests::VoidRequestRow;
