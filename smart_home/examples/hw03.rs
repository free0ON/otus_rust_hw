use std::collections::HashMap;

// Otus hw03 example application
// v 0.3.0
use smart_home::*;
use tracing_subscriber;

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .init();
    let home = Home::new(
        "1",
        "My Home",
        new_room!(
            "0",
            "Hallway",
            new_device!("0", "LedLamp", "Socket", "On", "127.0.0.1:7001")
        ),
    );
    // home.add_room(new_room!(
    //     "1",
    //     "Kitchen",
    //     new_device!("1", "Coffemat", "Saeco", "Off")
    // ));
    // home.add_room(new_room!(
    //     "2",
    //     "Living Room",
    //     new_device!("2", "TV", "Samsung", "On")
    // ));
}
