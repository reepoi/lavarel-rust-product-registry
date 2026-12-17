use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("manufacturers", |table| {
            table.id();
            table.text("description").nullable();
            table.string("email").nullable();
            table.string("entity_role").nullable();
            table.string("legal_entity_identifier").nullable();
            table.string("legal_entity_identifier_type").nullable();
            table.string("tax_id").nullable();
            table.text("url").nullable();
            table.string("work_phone").nullable();
            table.string("manufacturer_code").nullable();
            table.string("manufacturer_id").nullable();
            table.string("manufacturer_id_type").nullable();
            table.string("manufacturer_name").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("certification_agencies", |table| {
            table.id();
            table.text("description").nullable();
            table.string("email").nullable();
            table.string("entity_role").nullable();
            table.string("legal_entity_identifier").nullable();
            table.string("legal_entity_identifier_type").nullable();
            table.string("tax_id").nullable();
            table.text("url").nullable();
            table.string("work_phone").nullable();
            table.string("certification_agency_id").nullable();
            table.string("certification_agency_name").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("test_labs", |table| {
            table.id();
            table.text("description").nullable();
            table.string("email").nullable();
            table.string("entity_role").nullable();
            table.string("legal_entity_identifier").nullable();
            table.string("legal_entity_identifier_type").nullable();
            table.string("tax_id").nullable();
            table.text("url").nullable();
            table.string("work_phone").nullable();
            table.string("test_lab_id").nullable();
            table.string("test_lab_name").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("qualifying_agencies", |table| {
            table.id();
            table.text("description").nullable();
            table.string("email").nullable();
            table.string("entity_role").nullable();
            table.string("legal_entity_identifier").nullable();
            table.string("legal_entity_identifier_type").nullable();
            table.string("tax_id").nullable();
            table.text("url").nullable();
            table.string("work_phone").nullable();
            table.string("qualifying_agency_id").nullable();
            table.string("qualifying_agency_name").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("declaration_entities", |table| {
            table.id();
            table.text("description").nullable();
            table.string("email").nullable();
            table.string("entity_role").nullable();
            table.string("legal_entity_identifier").nullable();
            table.string("legal_entity_identifier_type").nullable();
            table.string("tax_id").nullable();
            table.text("url").nullable();
            table.string("work_phone").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("credit_ratings", |table| {
            table.id();
            table.morphs("entity");
            table.string("credit_score").nullable();
            table.string("credit_score_source").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("payment_methods", |table| {
            table.id();
            table.morphs("entity");
            table.string("payment_method_name").nullable();
            table.text("payment_token").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("comments", |table| {
            table.id();
            table.foreign_id("payment_method_id").references("payment_methods").cascade_on_delete();
            table.timestamp("comment_date").nullable();
            table.string("comment_id").nullable();
            table.string("comment_id_type").nullable();
            table.text("comment_text").nullable();
            table.timestamps();
        })
        .await?;

    Ok(())
}
