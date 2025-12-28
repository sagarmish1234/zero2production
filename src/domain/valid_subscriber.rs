use serde::Deserialize;

use crate::domain::{FormData, ValidEmail, ValidName, ValidationError};

#[derive(Deserialize)]
pub struct ValidatedSubscriber {
    pub email: ValidEmail,
    pub name: ValidName,
}

impl TryFrom<FormData> for ValidatedSubscriber {
    type Error = ValidationError;

    fn try_from(value: FormData) -> Result<Self, Self::Error> {
        Ok(Self {
            name: ValidName::try_new(&value.name).map_err(|_| ValidationError::EmptyName)?,
            email: ValidEmail::try_new(&value.email)?,
        })
    }
}
