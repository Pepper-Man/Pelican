use blam_tags::{TagField, TagFieldData};


pub fn get_int_field_val(field: &TagField) -> Result<i128, String> {
    match field.value() {
        Some(TagFieldData::CharInteger(value)) => Ok(value as i128),
        Some(TagFieldData::ShortInteger(value)) => Ok(value as i128),
        Some(TagFieldData::LongInteger(value)) => Ok(value as i128),
        Some(TagFieldData::Int64Integer(value)) => Ok(value as i128),
        Some(TagFieldData::ByteInteger(value)) => Ok(value as i128),
        Some(TagFieldData::WordInteger(value)) => Ok(value as i128),
        Some(TagFieldData::DwordInteger(value)) => Ok(value as i128),
        Some(TagFieldData::QwordInteger(value)) => Ok(value as i128),
        Some(_) => Err(format!("Field '{}' is type '{}', expected an integer", field.name(), field.type_name())),
        None => Err(format!("Field '{}' has no value", field.name()))
    }
}