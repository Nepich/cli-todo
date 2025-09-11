use std::fmt;

use chrono::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize, Debug)]
pub struct Todo {
    id: Uuid,
    created_at: DateTime<Utc>,
    point: String,
}

impl Todo {
    pub fn new(point: &str) -> Todo {
        Todo {
            id: Uuid::new_v4(),
            created_at: Utc::now(),
            point: point.to_string(),
        }
    }
}


impl fmt::Display for Todo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Задача создана: {}\nОписание: {}", self.created_at, self.point)
    }
}