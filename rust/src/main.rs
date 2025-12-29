mod proxy;

use proxy::manager::ProxyManager;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::error::Error;
// use std::sync::Arc;

#[derive(Debug, Serialize, Deserialize)]
struct Lead {
    name: String,
    phone: Option<String>,
    website: Option<String>,
}

async fn fetch_map_leads(
    proxy_manager: &ProxyManager,
    keyword: &str,
    location: &str,
) -> Result<Vec<Lead>, Box<dyn Error>> {
    // 1. Build client using the proxy manager with Chrome120 impersonation (manual headers)
    let client = proxy_manager.build_client().await?;

    // 2. Build search URL
    // Note: The 'hl=en' parameter ensures the results are in English
    let url = format!(
        "https://www.google.com/maps/search/{}+near+{}?hl=en",
        keyword, location
    );

    println!("Scraping: {}", url);

    let response = client
        .get(&url)
        .header("Referer", "https://www.google.com/")
        .send()
        .await?
        .text()
        .await?;

    // 3. Parse the HTML
    let document = Html::parse_document(&response);

    // Improved selectors
    // In many Google Maps static views, results are often in div containers.
    // The previous .fontHeadlineSmall is specific to one layout.
    // We try to find a container that looks like a result.

    // Note: This is still brittle on Google Maps due to obfuscation.
    // For a real production app, you would parse the "window.APP_INITIALIZATION_STATE"
    // script tag which contains the raw JSON data.

    let result_selector = Selector::parse("div[role='article'], .fontHeadlineSmall").unwrap();
    let _phone_selector =
        Selector::parse("button[data-tooltip='Copy phone number'] .fontBodyMedium").unwrap();
    let _website_selector = Selector::parse("a[data-tooltip='Open website']").unwrap();

    let mut leads = Vec::new();

    // If our primary selector fails to find anything, we might be blocked or the layout changed.
    for element in document.select(&result_selector) {
        // This extraction logic is simplified and depends heavily on which view Google serves (Desktop/Mobile/Lite).
        // Adjusting to capture the text cleanly.
        let name = element
            .text()
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_string();

        if name.is_empty() {
            continue;
        }

        // Example logic to try and find phone/website within the same container or nearby
        // (This part usually requires traversing up/down the DOM relative to the name,
        // or selecting a parent container first).

        // For demonstration, we'll try to find them if they exist in the element's children (unlikely for simple text nodes).
        // Real Google Maps scraping often iterates over larger cards.

        leads.push(Lead {
            name,
            phone: None, // Requires hierarchy based parsing
            website: None,
        });
    }

    Ok(leads)
}

#[tokio::main]
async fn main() {
    // Initialize ProxyManager with a list of proxies
    // In production, load these from a file or ENV
    let proxies = vec![
        // "http://user:pass@1.2.3.4:8080".to_string(),
        // "http://user:pass@5.6.7.8:8080".to_string(),
    ];

    let proxy_manager = ProxyManager::new(proxies);

    // Run scraper
    match fetch_map_leads(&proxy_manager, "Dental Clinic", "New York").await {
        Ok(leads) => {
            println!("Found {} leads.", leads.len());
            for lead in leads.iter().take(5) {
                println!("{:?}", lead);
            }
        }
        Err(e) => eprintln!("Error scraping: {}", e),
    }
}
