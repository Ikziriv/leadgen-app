use reqwest::{Client, Proxy};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct ProxyManager {
    proxies: Vec<String>,
    current_index: AtomicUsize,
}

impl ProxyManager {
    pub fn new(proxies: Vec<String>) -> Self {
        Self {
            proxies,
            current_index: AtomicUsize::new(0),
        }
    }

    // Get the next proxy in the list (Round Robin)
    fn get_next_proxy(&self) -> Option<&String> {
        if self.proxies.is_empty() {
            return None;
        }
        let index = self.current_index.fetch_add(1, Ordering::SeqCst);
        Some(&self.proxies[index % self.proxies.len()])
    }

    // Build a client using the next available proxy
    pub async fn build_client(&self) -> Result<Client, reqwest::Error> {
        let mut builder = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .danger_accept_invalid_certs(true); // Sometimes needed for specific proxy tunnels

        if let Some(proxy_url) = self.get_next_proxy() {
             if let Ok(proxy) = Proxy::all(proxy_url) {
                 builder = builder.proxy(proxy);
             }
        }

        builder.build()
    }
}