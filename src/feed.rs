use crate::{Stamp, digest, vn};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone};
use roxmltree::Node;
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct Feed {
    pub source: String,
    pub topic: String,
    pub lang: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub source: String,
    pub lang: String,
    pub topic: String,
    pub url: String,
    pub published: Stamp,
    pub first_seen: Stamp,
    pub feed: String,
    pub assumed_tz: bool,
}

fn timestamp(value: &str, local: bool) -> Option<(Stamp, bool)> {
    let date = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Ok(t) =
        DateTime::parse_from_rfc2822(&date).or_else(|_| DateTime::parse_from_rfc3339(&date))
    {
        return Some((t.with_timezone(&vn()), false));
    }
    // Tuổi Trẻ uses a 12-hour local clock, sometimes with a narrow no-break space.
    if local {
        let dt = NaiveDateTime::parse_from_str(&date, "%m/%d/%Y %I:%M:%S %p").ok()?;
        return Some((FixedOffset::from_local_datetime(&vn(), &dt).single()?, true));
    }
    None
}

pub fn canonical(value: &str) -> Option<String> {
    let mut url = Url::parse(value.trim()).ok()?;
    if url.scheme() != "https"
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    url.set_fragment(None);
    if url.query().is_some() {
        let pairs: Vec<_> = url
            .query_pairs()
            .filter(|(k, _)| {
                !k.starts_with("utm_")
                    && !matches!(k.as_ref(), "at_medium" | "at_campaign" | "fbclid" | "gclid")
            })
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        url.set_query(None);
        if !pairs.is_empty() {
            url.query_pairs_mut().extend_pairs(pairs);
        }
    }
    Some(url.into())
}

fn field(node: Node<'_, '_>, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        node.children()
            .find(|child| child.has_tag_name(*name))
            .and_then(|child| {
                if *name == "link"
                    && let Some(link) = child.attribute("href")
                {
                    return Some(link.to_owned());
                }
                let value = child
                    .descendants()
                    .filter(|n| n.is_text())
                    .filter_map(|n| n.text())
                    .collect::<String>();
                (!value.trim().is_empty()).then(|| value.trim().to_owned())
            })
    })
}

pub struct Parsed {
    pub total: usize,
    pub invalid: usize,
    pub items: Vec<Item>,
}

pub fn parse(
    xml: &str,
    feed: &Feed,
    start: Stamp,
    end: Stamp,
    seen: Stamp,
) -> Result<Parsed, String> {
    let document = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    if !matches!(
        document.root_element().tag_name().name(),
        "rss" | "feed" | "RDF"
    ) {
        return Err("Expected RSS or Atom".into());
    }
    let mut result = Parsed {
        total: 0,
        invalid: 0,
        items: vec![],
    };
    for node in document
        .descendants()
        .filter(|n| n.has_tag_name("item") || n.has_tag_name("entry"))
    {
        result.total += 1;
        let Some((published, assumed_tz)) = field(node, &["pubDate", "published", "date"])
            .and_then(|val| timestamp(&val, feed.source == "Tuổi Trẻ"))
        else {
            result.invalid += 1;
            continue;
        };
        if published < start || published >= end || published > seen {
            continue;
        }
        let url = node
            .children()
            .filter(|ch| {
                ch.has_tag_name("link") && ch.attribute("rel").unwrap_or("alternate") == "alternate"
            })
            .find_map(|ch| {
                ch.attribute("href")
                    .or_else(|| ch.text())
                    .and_then(canonical)
            });
        let title = field(node, &["title"]).map(|t| {
            html_escape::decode_html_entities(&t)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        });
        let (Some(url), Some(title)) = (url, title.filter(|s| !s.is_empty())) else {
            result.invalid += 1;
            continue;
        };
        result.items.push(Item {
            id: digest(url.as_bytes())[..16].into(),
            title,
            source: feed.source.clone(),
            lang: feed.lang.clone(),
            topic: feed.topic.clone(),
            url,
            published,
            first_seen: seen,
            feed: feed.url.clone(),
            assumed_tz,
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window;
    #[test]
    fn midnight_is_included_noon_is_excluded() {
        let (start, end) = window();
        let feed = Feed {
            source: "S".into(),
            topic: "T".into(),
            url: "https://example.org/rss".into(),
            lang: "en".into(),
        };
        let mut xml = "<rss><channel>".to_string();
        for (i, stamp) in [
            "2026-12-30T16:59:59Z",
            "2026-12-30T17:00:00Z",
            "2026-12-31T04:59:59Z",
            "2026-12-31T05:00:00Z",
            "bad",
        ]
        .iter()
        .enumerate()
        {
            xml += &format!(
                "<item><title><![CDATA[A &amp; B]]></title><link>https://example.org/{i}</link><pubDate>{stamp}</pubDate></item>"
            );
        }
        xml += "</channel></rss>";
        let parsed = parse(&xml, &feed, start, end, end).unwrap();
        assert_eq!(
            (parsed.total, parsed.invalid, parsed.items.len()),
            (5, 1, 2)
        );
        assert_eq!(parsed.items[0].title, "A & B");
        assert_eq!(parsed.items[0].published, start);
        assert_eq!(
            parse(&xml, &feed, start, end, start).unwrap().items.len(),
            1
        );
    }
    #[test]
    fn local_time_is_only_for_known_feed() {
        let raw = "12/31/2026 12:00:00 AM";
        assert_eq!(timestamp(raw, true), Some((window().0, true)));
        assert!(timestamp(raw, false).is_none());
        assert_eq!(
            timestamp("Thu, 31 Dec 2026 05:00:00 GMT", false),
            Some((window().1, false))
        );
    }
    #[test]
    fn cleaned_links() {
        assert_eq!(
            canonical("https://example.com/story?utm_source=x&id=1#section").as_deref(),
            Some("https://example.com/story?id=1")
        );
        assert!(canonical("javascript:alert(1)").is_none());
        assert!(canonical("https://user@example.org").is_none());
    }
}
