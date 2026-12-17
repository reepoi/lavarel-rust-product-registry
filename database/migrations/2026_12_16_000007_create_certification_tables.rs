use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("prod_certifications", |table| {
            table.id();
            table.morphs("product");
            table.foreign_id("certification_agency_id").nullable().references("certification_agencies").null_on_delete();
            table.foreign_id("test_lab_id").nullable().references("test_labs").null_on_delete();
            table.string("certificate_value").nullable();
            table.date("certification_date").nullable();
            table.date("certification_expiration_date").nullable();
            table.string("certification_name").nullable();
            table.string("certification_standard").nullable();
            table.text("description").nullable();
            table.text("file_folder_url").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("firmware", |table| {
            table.id();
            table.foreign_id("prod_certification_id").references("prod_certifications").cascade_on_delete();
            table.string("firmware_version").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("checksums", |table| {
            table.id();
            table.foreign_id("firmware_id").references("firmware").cascade_on_delete();
            table.text("checksum_detail").nullable();
            table.string("checksum_key").nullable();
            table.string("checksum_type").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("prod_declarations", |table| {
            table.id();
            table.morphs("product");
            table.foreign_id("declaration_entity_id").nullable().references("declaration_entities").null_on_delete();
            table.date("declaration_date").nullable();
            table.string("declaration_id").nullable();
            table.string("declaration_id_type").nullable();
            table.string("declaration_name").nullable();
            table.text("description").nullable();
            table.text("file_folder_url").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("prod_qualifications", |table| {
            table.id();
            table.morphs("product");
            table.foreign_id("qualifying_agency_id").nullable().references("qualifying_agencies").null_on_delete();
            table.date("qualification_expiration_date").nullable();
            table.date("qualification_listing_date").nullable();
            table.text("qualification_notes").nullable();
            table.timestamp("update_last").nullable();
            table.timestamps();
        })
        .await?;

    Ok(())
}
