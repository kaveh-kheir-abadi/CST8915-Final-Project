
use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Samsung Galaxy S25 Ultra".to_string(),
            price: 1299.99,
            description: "Premium smartphone with a high-resolution display, advanced camera and S Pen.".to_string(),
            image: "/galaxy.svg".to_string()
        },
        Product {
            id: 2,
            name: "Apple iPhone 16".to_string(),
            price: 999.99,
            description: "Powerful smartphone with an advanced camera and excellent performance.".to_string(),
            image: "/iphone.svg".to_string()
        },
        Product {
            id: 3,
            name: "Lenovo ThinkPad Laptop".to_string(),
            price: 899.99,
            description: "Reliable laptop designed for business, education and everyday productivity.".to_string(),
            image: "/laptop.svg".to_string()
        },
        Product {
            id: 4,
            name: "Samsung 55-inch Smart TV".to_string(),
            price: 649.99,
            description: "55-inch 4K smart television with streaming capabilities.".to_string(),
            image: "/tv.svg".to_string()
        },
        Product {
            id: 5,
            name: "Sony Wireless Headphones".to_string(),
            price: 249.99,
            description: "Wireless headphones with noise cancellation and high-quality audio.".to_string(),
            image: "/headphones.svg".to_string()
        },
        Product {
            id: 6,
            name: "Logitech Wireless Mouse".to_string(),
            price: 39.99,
            description: "Comfortable wireless mouse for everyday computing.".to_string(),
            image: "/mouse.svg".to_string()
        },
        Product {
            id: 7,
            name: "Apple iPad".to_string(),
            price: 499.99,
            description: "Versatile tablet for entertainment, learning and productivity.".to_string(),
            image: "/ipad.svg".to_string()
        },
        Product {
            id: 8,
            name: "Dell 27-inch Monitor".to_string(),
            price: 299.99,
            description: "27-inch monitor suitable for work and home office setups.".to_string(),
            image: "/monitor.svg".to_string()
        },
        Product {
            id: 9,
            name: "PlayStation 5".to_string(),
            price: 649.99,
            description: "Gaming console delivering high-performance gaming experiences.".to_string(),
            image: "/ps5.svg".to_string()
        },
        Product {
            id: 10,
            name: "Samsung Portable SSD 1TB".to_string(),
            price: 129.99,
            description: "Compact external solid-state drive with 1TB storage capacity.".to_string(),
            image: "/ssd.svg".to_string()
        }
    ]
}
