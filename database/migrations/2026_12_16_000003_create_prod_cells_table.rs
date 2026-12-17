use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("prod_cells", |table| {
            table.id();
            table.text("description").nullable();
            table.text("file_folder_url").nullable();
            table.string("manufacturer_upc").nullable();
            table.string("prod_code").nullable();
            table.text("prod_datasheet_file_folder_url").nullable();
            table.string("prod_id").nullable();
            table.string("prod_id_type").nullable();
            table.text("prod_manual_file_folder_url").nullable();
            table.string("prod_name").nullable();
            table.string("prod_type").nullable();
            table.text("safety_datasheet_file_folder_url").nullable();
            table.foreign_id("manufacturer_id").nullable().references("manufacturers").null_on_delete();
            table.string("cell_color").nullable();
            table.string("cell_configuration_type").nullable();
            table.string("cell_cut_type").nullable();
            table.string("cell_technology_type").nullable();
            table.timestamps();
        })
        .await?;

    Ok(())
}
