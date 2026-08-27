/// Saves a validation in both current and legacy storage tables.
pub(crate) fn save_validation(
    db: &mut postgres::Client,
    validation: &Validation,
) -> Result<(), ApiError> {
    let data = serde_json::to_string(validation)?;
    for table in [VALIDATIONS, RELEASE_CHECKS] {
        json_insert(
            db,
            Query::insert()
                .into_table(Alias::new(table))
                .columns([
                    Alias::new("id"),
                    Alias::new("data"),
                    Alias::new("created_at"),
                ])
                .values_panic([
                    validation.id.clone().into(),
                    data.clone().into(),
                    validation.created_at.clone().into(),
                ])
                .on_conflict(
                    OnConflict::column(Alias::new("id"))
                        .update_columns([Alias::new("data"), Alias::new("created_at")])
                        .to_owned(),
                )
                .to_owned(),
        )?;
    }
    Ok(())
}
