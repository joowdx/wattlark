use laravel::db::{self, AnyTransaction};

// The icon an owner gives a shop, made light by the server (020 data-model.md). A shop without one
// has no row, and nothing of the uploaded file is kept. The ids are text, as `shops.id` is.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shop_icons", |table| {
            table.text("id").primary();
            table.text("shop_id").unique().references("shops");
            table.enumeration("kind", ["svg", "webp"]);
            table.enumeration("background", ["white", "black", "transparent"]);
            table.binary("picture");
            table.binary("app_picture").nullable();
            table.string("version").length(16);
            table.big_integer("set_ms");
            table.check(
                "shop_icons_picture_size",
                db::raw!("length(picture) <= CASE kind WHEN 'svg' THEN 204800 ELSE 102400 END"),
            );
            table.check(
                "shop_icons_app_picture_size",
                db::raw!("length(app_picture) <= 102400"),
            );
            table.check(
                "shop_icons_app_picture_of_a_drawing",
                db::raw!("(kind = 'svg') = (app_picture IS NOT NULL)"),
            );
            table.check(
                "shop_icons_version_length",
                db::raw!("length(version) = 16"),
            );
        })
        .await
}
