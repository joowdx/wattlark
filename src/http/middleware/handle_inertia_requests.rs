use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::http::resources::{
    Banner, Frame, Labels, OfflineDevice, ShopChoice, ShopIconResource, StockRow, UserResource,
};
use crate::models::{IconMark, PaymentUndoRequest, Shop, User, VoidRequest};
use crate::services::payment_rows::PaymentRows;
use crate::services::{Clock, LiveFeed, held_records, unpaid_orders};

const LAST_SHOP: &str = "last_shop";

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let owner = request.user::<User>().await?;
        // An attendant sees only their own shop, so any other `{shop}` is a 404 (003 R12).
        let shops = match &owner {
            Some(user) if user.is_attendant() => match user.shop_id {
                Some(id) => Shop::query().filter(Shop::id.eq(id)).get().await?,
                None => Vec::new(),
            },
            Some(_) => {
                Shop::query()
                    .order_by(Shop::created_ms)
                    .order_by(Shop::name)
                    .get()
                    .await?
            }
            None => Vec::new(),
        };
        // A guest has no shops; leave the 404 to after Authenticate has sent them to sign in.
        let current = match owner {
            Some(_) => current_shop(request, &shops)?,
            None => None,
        };
        let icons = IconMark::of_shops(shops.iter().map(|shop| shop.id)).await?;
        let icon = |shop: &Shop| icons.get(&shop.id).map(ShopIconResource::from);
        let current_id = current.map(|shop| shop.id);
        let signed_in = owner.is_some();
        let role = owner.as_ref().map(|user| user.role);
        let is_owner = owner.as_ref().is_some_and(User::is_owner);
        let stock_shop = current.filter(|_| is_owner).cloned();
        let frame_shop = stock_shop.clone();
        Ok(props! {
            role => role,
            owner => owner.map(UserResource::from),
            shops => shops.iter().map(|shop| ShopChoice::new(shop, icon(shop))).collect::<Vec<_>>(),
            currentShop => current.map(|shop| json!({
                "id": shop.id,
                "name": shop.name,
                "time_zone": shop.time_zone,
                "gap_threshold_s": shop.gap_threshold_s,
                "currency": shop.currency,
                "icon": icon(shop),
            })),
            banners => inertia::try_lazy(move || async move {
                if signed_in { Banner::current(current_id).await } else { Ok(Vec::new()) }
            }),
            labels => inertia::once(async || Labels::shared()),
            // What waits for the owner's answer in this shop: voids (AS3-8), and payments to take
            // back (014 FR-035).
            pendingVoids => inertia::try_lazy(move || async move {
                match current_id {
                    Some(shop) if is_owner => waiting_requests(shop).await.map(Some),
                    _ => Ok(None),
                }
            }),
            // The orders of this shop that nobody has paid (014 FR-036).
            unpaidOrders => inertia::try_lazy(move || async move {
                match current_id {
                    Some(shop) if is_owner => unpaid_orders::count(shop).await.map(Some),
                    _ => Ok(None),
                }
            }),
            // The payments of this shop that need a look, of any day (026 FR-026).
            paymentsToCheck => inertia::try_lazy(move || async move {
                match current_id {
                    Some(shop) if is_owner => {
                        PaymentRows::of(shop).await?.to_check().await.map(Some)
                    }
                    _ => Ok(None),
                }
            }),
            // The held records of this shop, and the tablets that may still bring some (013 AS6-1).
            heldRecords => inertia::try_lazy(move || async move {
                match current_id {
                    Some(shop) if is_owner => held_records::count(shop).await.map(Some),
                    _ => Ok(None),
                }
            }),
            offlineDevices => inertia::try_lazy(move || async move {
                match current_id {
                    Some(shop) if is_owner => OfflineDevice::of(shop).await,
                    _ => Ok(Vec::new()),
                }
            }),
            // The side list and the bottom bar (011 routes.md); reloaded alone every 30 s.
            frame => inertia::try_lazy(move || {
                let shop = frame_shop.clone();
                async move {
                    let Some(shop) = shop else { return Ok(None) };
                    let live = laravel::resolve::<LiveFeed>().await?.snapshot();
                    let now_ms = laravel::resolve::<dyn Clock>().await?.wall_ms();
                    Frame::load(&shop, &live, now_ms).await.map(Some)
                }
            }),
            // The owner's count of active products low or below zero in this shop (AS6-1).
            stockAlerts => inertia::try_lazy(move || {
                let shop = stock_shop.clone();
                async move {
                    match shop {
                        Some(shop) => StockRow::active(&shop).await.map(|rows| {
                            Some(rows.iter().filter(|r| r.low || r.below_zero).count())
                        }),
                        None => Ok(None),
                    }
                }
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

async fn waiting_requests(shop: Uuid) -> laravel::Result<usize> {
    let voids = VoidRequest::pending_in(shop).await?;
    Ok(voids + PaymentUndoRequest::pending_in(shop).await?)
}

/// The shop named in the route, else the one last visited, else the first. A shop route remembers
/// its shop; an unknown one is a 404.
fn current_shop<'a>(request: &Request, shops: &'a [Shop]) -> laravel::Result<Option<&'a Shop>> {
    let session = request.session().ok();
    if let Some(param) = request.route("shop") {
        let shop = param
            .parse::<Uuid>()
            .ok()
            .and_then(|id| shops.iter().find(|shop| shop.id == id));
        let Some(shop) = shop else {
            laravel::abort!(404);
        };
        if let Some(session) = session {
            session.put(LAST_SHOP, shop.id);
        }
        return Ok(Some(shop));
    }
    let last = session.and_then(|session| session.get::<Uuid>(LAST_SHOP));
    Ok(last
        .and_then(|id| shops.iter().find(|shop| shop.id == id))
        .or(shops.first()))
}
