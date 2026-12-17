use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("alternative_identifiers", |table| {
            table.id();
            table.morphs("identifiable");
            table.text("description").nullable();
            table.string("identifier").nullable();
            table.string("identifier_type").nullable();
            table.string("source_name").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("dimensions", |table| {
            table.id();
            table.morphs("dimensionable");
            table.double("height").nullable();
            table.string("height_unit").nullable();
            table.integer("height_decimals").nullable();
            table.integer("height_precision").nullable();
            table.double("length").nullable();
            table.string("length_unit").nullable();
            table.integer("length_decimals").nullable();
            table.integer("length_precision").nullable();
            table.double("mass").nullable();
            table.string("mass_unit").nullable();
            table.integer("mass_decimals").nullable();
            table.integer("mass_precision").nullable();
            table.double("weight").nullable();
            table.string("weight_unit").nullable();
            table.integer("weight_decimals").nullable();
            table.integer("weight_precision").nullable();
            table.double("width").nullable();
            table.string("width_unit").nullable();
            table.integer("width_decimals").nullable();
            table.integer("width_precision").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("packages", |table| {
            table.id();
            table.morphs("product");
            table.text("description").nullable();
            table.big_integer("quantity").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("warranties", |table| {
            table.id();
            table.morphs("product");
            table.text("description").nullable();
            table.text("file_folder_url").nullable();
            table.double("warranty_duration").nullable();
            table.string("warranty_duration_unit").nullable();
            table.integer("warranty_duration_decimals").nullable();
            table.integer("warranty_duration_precision").nullable();
            table.date("warranty_effective_date").nullable();
            table.date("warranty_expiration_date").nullable();
            table.string("warranty_id").nullable();
            table.string("warranty_id_type").nullable();
            table.string("warranty_name").nullable();
            table.string("warranty_type").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("source_countries", |table| {
            table.id();
            table.morphs("product");
            table.text("attestation_url").nullable();
            table.double("country_cost_percentage").nullable();
            table.string("country_cost_percentage_unit").nullable();
            table.integer("country_cost_percentage_decimals").nullable();
            table.integer("country_cost_percentage_precision").nullable();
            table.string("country_of_manufacture").nullable();
            table.boolean("country_of_manufacture_is_not_pfe").nullable();
            table.boolean("country_of_ownership_is_not_pfe").nullable();
            table.boolean("manufacturer_is_not_pfe").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("prod_specifications", |table| {
            table.id();
            table.morphs("product");
            table.text("description").nullable();
            table.string("specification_name").nullable();
            table.string("specification_type").nullable();
            table.string("specification_unit").nullable();
            table.string("specification_value").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("communication_stacks", |table| {
            table.id();
            table.morphs("product");
            table.string("application_protocol").nullable();
            table.string("certification_standard").nullable();
            table.string("physical_layer").nullable();
            table.string("transport_layer").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("compatible_products", |table| {
            table.id();
            table.morphs("product");
            table.foreign_id("manufacturer_id").nullable().references("manufacturers").null_on_delete();
            table.string("prod_code").nullable();
            table.string("prod_id").nullable();
            table.string("prod_id_type").nullable();
            table.string("prod_name").nullable();
            table.string("prod_type").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("substitute_products", |table| {
            table.id();
            table.morphs("product");
            table.foreign_id("manufacturer_id").nullable().references("manufacturers").null_on_delete();
            table.string("prod_code").nullable();
            table.string("prod_id").nullable();
            table.string("prod_id_type").nullable();
            table.string("prod_name").nullable();
            table.string("prod_type").nullable();
            table.timestamps();
        })
        .await?;

    Ok(())
}
