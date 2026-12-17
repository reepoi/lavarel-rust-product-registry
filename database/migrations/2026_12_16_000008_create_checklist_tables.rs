use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("hardware_boms", |table| {
            table.id();
            table.morphs("product");
            table.text("file_folder_url").nullable();
            table.string("hardware_bom_id").nullable();
            table.string("hardware_bom_id_type").nullable();
            table.string("hardware_bom_version").nullable();
            table.string("prod_code").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("checklists", |table| {
            table.id();
            table.foreign_id("hardware_bom_id").references("hardware_boms").cascade_on_delete();
            table.timestamp("checklist_date").nullable();
            table.string("checklist_template_id").nullable();
            table.string("checklist_template_id_type").nullable();
            table.text("description").nullable();
            table.string("transaction_id").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("questions", |table| {
            table.id();
            table.foreign_id("checklist_id").references("checklists").cascade_on_delete();
            table.double("answer_range_max").nullable();
            table.integer("answer_range_max_decimals").nullable();
            table.integer("answer_range_max_precision").nullable();
            table.double("answer_range_min").nullable();
            table.integer("answer_range_min_decimals").nullable();
            table.integer("answer_range_min_precision").nullable();
            table.string("answer_type").nullable();
            table.big_integer("display_seq_number").nullable();
            table.text("question_help").nullable();
            table.string("question_id").nullable();
            table.text("question_label").nullable();
            table.string("question_units").nullable();
            table.string("requirement_level").nullable();
            table.text("requirement_notes").nullable();
            table.string("section_name").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("answer_options", |table| {
            table.id();
            table.foreign_id("question_id").references("questions").cascade_on_delete();
            table.string("value");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("answers", |table| {
            table.id();
            table.foreign_id("checklist_id").references("checklists").cascade_on_delete();
            table.string("answer_value").nullable();
            table.text("file_folder_url").nullable();
            table.string("question_id").nullable();
            table.string("transaction_line_id").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("answer_values", |table| {
            table.id();
            table.foreign_id("answer_id").references("answers").cascade_on_delete();
            table.string("value");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("scopes", |table| {
            table.id();
            table.morphs("scopeable");
            table.text("description").nullable();
            table.text("file_folder_url").nullable();
            table.string("scope_id").nullable();
            table.string("scope_type").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.morphs("taggable");
            table.string("value");
            table.timestamps();
        })
        .await?;

    Ok(())
}
