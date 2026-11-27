use std::{io, path::Path};
use blam_tags::{TagFile, TagReadError};

pub fn get_path_from_user(message: &str) -> String {
    loop {
        println!("{message}");

        let mut input_path = String::new();
        match io::stdin().read_line(&mut input_path) {
            Ok(_) => return input_path.trim().to_string(),
            Err(e) => eprintln!("Failed to read input: {e}. Please try again.")
        }
    }
}

pub fn validate_tag_path(tag_path: &Path) -> Result<TagFile, TagReadError> {
    match TagFile::read(tag_path) {
        Ok(tag) => Ok(tag),
        Err(e) => {
            eprintln!("Tag could not be read at '{}'! Check that the path is valid. Error: {e}", tag_path.display());
            Err(e)
        }
    }
}