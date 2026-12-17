use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contacts", |table| {
            table.id();
            table.morphs("contactable");
            table.string("contact_id").nullable();
            table.string("contact_type").nullable();
            table.text("description").nullable();
            table.string("email").nullable();
            table.string("first_name").nullable();
            table.string("home_phone").nullable();
            table.string("last_name").nullable();
            table.string("middle_name").nullable();
            table.string("mobile_phone").nullable();
            table.string("preferred_contact_method").nullable();
            table.string("timezone").nullable();
            table.string("title").nullable();
            table.text("url").nullable();
            table.string("work_phone").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("addresses", |table| {
            table.id();
            table.morphs("addressable");
            table.string("addr_line1").nullable();
            table.string("addr_line2").nullable();
            table.string("addr_line3").nullable();
            table.string("address_id").nullable();
            table.string("address_type").nullable();
            table.string("city").nullable();
            table.string("country").nullable();
            table.string("county").nullable();
            table.text("description").nullable();
            table.string("state_province").nullable();
            table.string("zip_postal_code").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("locations", |table| {
            table.id();
            table.morphs("locatable");
            table.double("altitude").nullable();
            table.string("altitude_unit").nullable();
            table.integer("altitude_decimals").nullable();
            table.integer("altitude_precision").nullable();
            table.text("description").nullable();
            table.double("elevation").nullable();
            table.string("elevation_unit").nullable();
            table.integer("elevation_decimals").nullable();
            table.integer("elevation_precision").nullable();
            table.double("latitude").nullable();
            table.string("latitude_unit").nullable();
            table.integer("latitude_decimals").nullable();
            table.integer("latitude_precision").nullable();
            table.string("location_determination_method").nullable();
            table.string("location_id").nullable();
            table.string("location_type").nullable();
            table.double("longitude").nullable();
            table.string("longitude_unit").nullable();
            table.integer("longitude_decimals").nullable();
            table.integer("longitude_precision").nullable();
            table.timestamps();
        })
        .await?;

    Ok(())
}
