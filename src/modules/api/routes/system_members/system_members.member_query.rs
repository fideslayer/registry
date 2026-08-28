use sea_query::{Alias, Expr, ExprTrait};

/// Projects a persisted System identifier as text for API output.
pub(crate) fn system_id_as_text() -> sea_query::SimpleExpr {
    Expr::col(Alias::new("system_id")).cast_as(Alias::new("text"))
}
