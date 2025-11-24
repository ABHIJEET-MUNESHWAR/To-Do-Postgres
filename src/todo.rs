/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   21-11-2025
    Time:   08:18 pm
*/

use sea_orm::prelude::*;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, DeriveEntityModel, Default, Serialize)]
#[sea_orm(table_name = "todos")]

pub struct Model {
    #[sea_orm(primary_key)]
    id: i32,
    content: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    //
}

impl ActiveModelBehavior for ActiveModel {}
