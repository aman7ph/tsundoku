use std::{
    error::Error,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use reqwest::{
    Client,
    dns::{Addrs, Name, Resolve, Resolving},
    header::{ACCEPT, CONTENT_TYPE},
    redirect::Policy,
};
use scraper::{ElementRef, Html, Selector};
use url::{Host, Url};

const USER_AGENT: &str =
    "Mozilla/5.0 (compatible; TsundokuBot/0.1; +https://github.com/aman7ph/tsundoku)";
const TOTAL_TIMEOUT: Duration = Duration::from_secs(8);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_REDIRECTS: usize = 5;
/// Only the start of the page is read: the title and the meta tags are at the top
const MAX_BODY_BYTES: usize = 256 * 1024;
const MAX_TITLE_CHARS: usize = 200;
const MAX_URL_CHARS: usize = 2048;

#[derive(Default)]
pub struct LinkMetadata {
    pub title: Option<String>,
    /// The page's own picture (what sites publish for link previews)
    pub image_url: Option<String>,
    /// The site's icon
    pub icon_url: Option<String>,
}

/// Builds the HTTP client used for lookups. It is separate from the client that talks to Google.
pub fn build_client() -> Client {
    let redirects = Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS {
            attempt.error("too many redirects")
        } else if !is_allowed(attempt.url()) {
            attempt.error("redirect to a blocked address")
        } else {
            attempt.follow()
        }
    });

    Client::builder()
        .dns_resolver(Arc::new(PublicOnlyResolver))
        .redirect(redirects)
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(TOTAL_TIMEOUT)
        .user_agent(USER_AGENT)
        .build()
        .expect("failed to build the link lookup client")
}

/// Never fails: when the page cannot be read, the result is simply empty.
pub async fn fetch(client: Client, url: String) -> LinkMetadata {
    match try_fetch(&client, &url).await {
        Ok(found) => found,
        Err(reason) => {
            eprintln!("link lookup failed: {reason}");
            LinkMetadata::default()
        }
    }
}

async fn try_fetch(client: &Client, raw: &str) -> Result<LinkMetadata, String> {
    let url = Url::parse(raw).map_err(|err| err.to_string())?;
    if !is_allowed(&url) {
        return Err("address not allowed".into());
    }

    let mut response = client
        .get(url)
        .header(ACCEPT, "text/html,application/xhtml+xml")
        .send()
        .await
        .map_err(|err| err.to_string())?;

    if !response.status().is_success() {
        return Err(format!("the site answered {}", response.status()));
    }

    let is_html = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("html"));
    if !is_html {
        return Err("not an HTML page".into());
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|err| err.to_string())? {
        body.extend_from_slice(&chunk);
        if body.len() >= MAX_BODY_BYTES {
            body.truncate(MAX_BODY_BYTES);
            break;
        }
    }

    // The final address after redirects, so relative links resolve correctly
    let base = response.url().clone();
    Ok(parse(&String::from_utf8_lossy(&body), &base))
}

fn parse(html: &str, base: &Url) -> LinkMetadata {
    let document = Html::parse_document(html);

    let title = meta_content(
        &document,
        &[
            r#"meta[property="og:title"]"#,
            r#"meta[name="twitter:title"]"#,
        ],
    )
    .or_else(|| first_element(&document, "title").map(|element| element.text().collect::<String>()))
    .and_then(|text| tidy(&text, MAX_TITLE_CHARS));

    let image_url = meta_content(
        &document,
        &[
            r#"meta[property="og:image"]"#,
            r#"meta[name="twitter:image"]"#,
        ],
    )
    .and_then(|href| resolve(base, &href));

    LinkMetadata {
        title,
        image_url,
        icon_url: find_icon(&document, base),
    }
}

fn first_element<'a>(document: &'a Html, css: &str) -> Option<ElementRef<'a>> {
    let selector = Selector::parse(css).ok()?;
    document.select(&selector).next()
}

fn meta_content(document: &Html, selectors: &[&str]) -> Option<String> {
    selectors.iter().find_map(|css| {
        let content = first_element(document, css)?.value().attr("content")?;
        (!content.trim().is_empty()).then(|| content.to_string())
    })
}

/// Collapses whitespace and shortens long text. None when nothing is left.
fn tidy(text: &str, max_chars: usize) -> Option<String> {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!collapsed.is_empty()).then(|| collapsed.chars().take(max_chars).collect())
}

/// An absolute http(s) address for `href`, or None
fn resolve(base: &Url, href: &str) -> Option<String> {
    let url = base.join(href.trim()).ok()?;
    let valid = matches!(url.scheme(), "http" | "https") && url.as_str().len() <= MAX_URL_CHARS;
    valid.then(|| url.to_string())
}

fn find_icon(document: &Html, base: &Url) -> Option<String> {
    // Phone-friendly icons first: the app cannot draw SVG icons
    for css in [r#"link[rel="apple-touch-icon"]"#, r#"link[rel~="icon"]"#] {
        let Ok(selector) = Selector::parse(css) else {
            continue;
        };

        for link in document.select(&selector) {
            let element = link.value();
            let Some(href) = element.attr("href") else {
                continue;
            };

            let is_svg = href.to_ascii_lowercase().contains(".svg")
                || element
                    .attr("type")
                    .is_some_and(|kind| kind.contains("svg"));
            if is_svg {
                continue;
            }
            if let Some(found) = resolve(base, href) {
                return Some(found);
            }
        }
    }

    resolve(base, "/favicon.ico")
}

fn is_public_ipv4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local() // includes the cloud metadata address 169.254.169.254
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || octets[0] == 0
        || (octets[0] == 100 && (octets[1] & 0b1100_0000) == 64) // shared address space 100.64.0.0/10
        || octets[0] >= 240) // reserved
}

fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_ipv4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => is_public_ipv4(v4),
            None => {
                !(v6.is_unspecified()
                    || v6.is_loopback()
                    || v6.is_multicast()
                    || v6.is_unique_local()
                    || v6.is_unicast_link_local())
            }
        },
    }
}

/// Only http(s), and never an address that points inside a private network.
/// Names are checked when they are looked up (see `PublicOnlyResolver`).
fn is_allowed(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && match url.host() {
            Some(Host::Domain(_)) => true,
            Some(Host::Ipv4(ip)) => is_public_ipv4(ip),
            Some(Host::Ipv6(ip)) => is_public_ip(IpAddr::V6(ip)),
            None => false,
        }
}

/// Looks names up like the system does, but drops every non-public answer,
/// so a name that points at a private address cannot be used to reach it.
struct PublicOnlyResolver;

impl Resolve for PublicOnlyResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let found = tokio::net::lookup_host((name.as_str(), 0)).await?;
            let addrs: Vec<SocketAddr> = found.filter(|addr| is_public_ip(addr.ip())).collect();

            if addrs.is_empty() {
                let reason: Box<dyn Error + Send + Sync> = "the address is not public".into();
                return Err(reason);
            }

            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}
