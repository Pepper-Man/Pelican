mod input_handler;

fn main() {
    let ek_root_path = input_handler::get_path_from_user("Please enter path to editing kit root folder:");

    let mut root_tag_path;
    loop {
        root_tag_path = input_handler::get_path_from_user("Please enter path to the tag you want to collect references for:");

        match input_handler::validate_tag_path(&root_tag_path) {
            Ok(tag) => break tag,
            Err(_) => {} // validate_tag_path already printed error
        }
    };

    println!("EK path: {ek_root_path}");
    println!("Root tag: {root_tag_path}");
}