//! Fetch an edition from the configured RSS sources or retrieve its public HF release.
mod feed;

use chrono::{DateTime, FixedOffset, TimeZone, Timelike, Utc};
use feed::{Feed, Item};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    env, fs,
    io::Write,
    path::Path,
    thread,
    time::Duration,
};
use ureq::Agent;

type Stamp = DateTime<FixedOffset>;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const REPO: &str = "SHIRMTRY/nhip-sang-2026-12-31";
const CATALOG: &str = include_str!("../feeds.tsv");
const LIMIT: u64 = 8 * 1024 * 1024;
fn vn() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).unwrap()
}
fn now() -> Stamp {
    Utc::now().with_timezone(&vn()).with_nanosecond(0).unwrap()
}
fn window() -> (Stamp, Stamp) {
    let start = vn().with_ymd_and_hms(2026, 12, 31, 0, 0, 0).unwrap();
    (start, start + chrono::Duration::days(1))
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(14)))
        .user_agent("NhipSang/1.0 (+https://github.com/shirmtry/nhip-sang-2026-12-31)")
        .https_only(true)
        .build()
        .into()
}
fn download(agent: &Agent, url: &str) -> Result<Vec<u8>> {
    Ok(agent
        .get(url)
        .call()?
        .body_mut()
        .with_config()
        .limit(LIMIT)
        .read_to_vec()?)
}
fn catalog() -> Result<Vec<Feed>> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(CATALOG.as_bytes());
    Ok(reader
        .deserialize()
        .collect::<std::result::Result<_, _>>()?)
}
#[derive(Serialize, Deserialize, Debug)]
struct Report {
    #[serde(flatten)]
    feed: Feed,
    checked_at: Stamp,
    status: String,
    total: usize,
    invalid: usize,
    in_window: usize,
}
#[derive(Serialize, Deserialize, Debug)]
struct Manifest {
    start: Stamp,
    end_exclusive: Stamp,
    fetched_at: Stamp,
    count: usize,
    sha256: String,
    added: usize,
    feeds: Vec<Report>,
}
fn collect(agent: &Agent, feed: Feed, start: Stamp, end: Stamp) -> (Report, Vec<Item>) {
    let mut report = Report {
        feed,
        checked_at: now(),
        status: "unavailable".into(),
        total: 0,
        invalid: 0,
        in_window: 0,
    };
    let result = download(agent, &report.feed.url).and_then(|data| {
        report.checked_at = now();
        Ok(feed::parse(
            std::str::from_utf8(&data)?,
            &report.feed,
            start,
            end,
            report.checked_at,
        )?)
    });
    match result {
        Ok(parsed) => {
            report.status = "ok".into();
            report.total = parsed.total;
            report.invalid = parsed.invalid;
            report.in_window = parsed.items.len();
            (report, parsed.items)
        }
        Err(error) => {
            report.checked_at = now();
            eprintln!("{}: {error}", report.feed.url);
            (report, vec![])
        }
    }
}
fn read_rows(bytes: &[u8], start: Stamp, end: Stamp) -> Result<Vec<Item>> {
    let mut ids = HashSet::new();
    let mut items = vec![];
    for line in std::str::from_utf8(bytes)?.lines() {
        let item: Item = serde_json::from_str(line)?;
        if item.published < start
            || item.published >= end
            || item.first_seen < item.published
            || item.title.trim().is_empty()
            || feed::canonical(&item.url).as_deref() != Some(&item.url)
            || item.id != digest(item.url.as_bytes())[..16]
            || !ids.insert(item.id.clone())
        {
            return Err(format!("invalid or duplicate row {}", item.id).into());
        }
        items.push(item);
    }
    if items.is_empty() {
        return Err("empty snapshot".into());
    }
    Ok(items)
}
fn save(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    let temp = dir.join(format!("{name}.tmp"));
    fs::write(&temp, bytes)?;
    fs::rename(temp, dir.join(name))?;
    Ok(())
}
fn fetch(dir: &Path) -> Result<()> {
    let (start, day_end) = window();
    // Freeze one cutoff for all feeds, including the current second.
    let end_exclusive = day_end.min(now() + chrono::Duration::seconds(1));
    if end_exclusive <= start {
        return Err("edition date has not started".into());
    }
    let feeds = catalog()?;
    let mut map = BTreeMap::new();
    let path = dir.join("news.jsonl");
    if path.try_exists()? {
        verify(dir)?;
        for item in read_rows(&fs::read(path)?, start, end_exclusive)? {
            map.insert(item.id.clone(), item);
        }
    }
    let before = map.len();
    let mut reports = vec![];
    let client = agent();
    // Bound concurrent requests and always merge in the same catalog order.
    for group in feeds.chunks(6) {
        let workers: Vec<_> = group
            .iter()
            .map(|f| {
                let feed = f.clone();
                let client = client.clone();
                thread::spawn(move || collect(&client, feed, start, end_exclusive))
            })
            .collect();
        for worker in workers {
            let (report, items) = worker.join().map_err(|_| "feed worker failed")?;
            println!(
                "{:>3} {} {} {}",
                report.in_window, report.status, report.feed.source, report.feed.topic
            );
            for item in items {
                map.entry(item.id.clone()).or_insert(item);
            }
            reports.push(report);
        }
    }
    let ok = reports.iter().filter(|r| r.status == "ok").count();
    if ok * 2 < feeds.len() || map.is_empty() {
        return Err("too few feeds or no data, preserving previous files".into());
    }
    let mut items: Vec<_> = map.into_values().collect();
    items.sort_by(|a, b| b.published.cmp(&a.published).then(a.id.cmp(&b.id)));
    let mut json = Vec::new();
    for item in &items {
        serde_json::to_writer(&mut json, item)?;
        json.write_all(b"\n")?;
    }
    let manifest = Manifest {
        start,
        end_exclusive,
        fetched_at: now(),
        count: items.len(),
        sha256: digest(&json),
        added: items.len() - before,
        feeds: reports,
    };
    let raw = serde_json::to_vec_pretty(&manifest)?;
    validate(&raw, &json)?;
    fs::create_dir_all(dir)?;
    save(dir, "news.jsonl", &json)?;
    save(dir, "manifest.json", &raw)?;
    println!(
        "{} items (+{}), {ok}/{} feeds, {}",
        manifest.count,
        manifest.added,
        feeds.len(),
        manifest.fetched_at
    );
    Ok(())
}
fn validate(raw: &[u8], body: &[u8]) -> Result<()> {
    let manifest: Manifest = serde_json::from_slice(raw)?;
    let (start, day_end) = window();
    if digest(body) != manifest.sha256
        || manifest.start != start
        || manifest.end_exclusive <= start
        || manifest.end_exclusive > day_end
        || manifest.start.offset() != &vn()
        || manifest.end_exclusive.offset() != &vn()
    {
        return Err("checksum or edition mismatch".into());
    }
    let rows = read_rows(body, manifest.start, manifest.end_exclusive)?;
    let feeds: BTreeMap<_, _> = manifest
        .feeds
        .iter()
        .map(|r| (r.feed.url.as_str(), r))
        .collect();
    if feeds.is_empty()
        || feeds.len() != manifest.feeds.len()
        || manifest.added > manifest.count
        || manifest.feeds.iter().any(|f| {
            f.checked_at > manifest.fetched_at
                || f.in_window + f.invalid > f.total
                || !matches!(f.status.as_str(), "ok" | "unavailable")
        })
    {
        return Err("invalid feed manifest".into());
    }
    for row in &rows {
        let f = feeds
            .get(row.feed.as_str())
            .ok_or("row references an unknown feed")?;
        if row.source != f.feed.source
            || row.topic != f.feed.topic
            || row.lang != f.feed.lang
            || (row.assumed_tz && row.source != "Tuổi Trẻ")
            || row.published.offset() != &vn()
            || row.first_seen.offset() != &vn()
        {
            return Err(format!("inconsistent metadata for {}", row.id).into());
        }
    }
    if manifest.count != rows.len()
        || rows.iter().any(|r| r.first_seen > manifest.fetched_at)
        || rows.windows(2).any(|p| p[0].published < p[1].published)
    {
        return Err("invalid row count or chronology".into());
    }
    println!("OK · {} rows · SHA-256 {}", rows.len(), manifest.sha256);
    Ok(())
}
fn verify(dir: &Path) -> Result<()> {
    validate(
        &fs::read(dir.join("manifest.json"))?,
        &fs::read(dir.join("news.jsonl"))?,
    )
}
fn pull(dir: &Path, revision: &str) -> Result<()> {
    if revision != "main"
        && !(revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err("expected main or a 40-character commit id".into());
    }
    let client = agent();
    // Resolve the branch once, so a new commit between GETs cannot mix revisions.
    #[derive(Deserialize)]
    struct DatasetInfo {
        sha: String,
    }
    let resolved = if revision == "main" {
        let api = format!("https://huggingface.co/api/datasets/{REPO}");
        let info: DatasetInfo = serde_json::from_slice(&download(&client, &api)?)?;
        if info.sha.len() != 40 || !info.sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid Hub revision".into());
        }
        info.sha
    } else {
        revision.to_owned()
    };
    println!("HF · {REPO}@{resolved}");
    let base = format!("https://huggingface.co/datasets/{REPO}/resolve/{resolved}");
    let raw = download(&client, &format!("{base}/manifest.json"))?;
    let body = download(&client, &format!("{base}/data/news.jsonl"))?;
    validate(&raw, &body)?;
    fs::create_dir_all(dir)?;
    save(dir, "news.jsonl", &body)?;
    save(dir, "manifest.json", &raw)
}
fn main() -> Result<()> {
    let args = env::args().collect::<Vec<_>>();
    match args.get(1).map(String::as_str) {
        Some("fetch") => fetch(Path::new(args.get(2).map_or("docs/data", String::as_str))),
        Some("verify") => verify(Path::new(args.get(2).map_or("docs/data", String::as_str))),
        Some("pull") => pull(
            Path::new(args.get(2).map_or(".cache/hf", String::as_str)),
            args.get(3).map_or("main", String::as_str),
        ),
        _ => Err("usage: nhip-sang fetch [DIR] | verify [DIR] | pull [DIR] [HF_REVISION]".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Vec<u8>, Vec<u8>) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/data");
        (
            fs::read(path.join("manifest.json")).unwrap(),
            fs::read(path.join("news.jsonl")).unwrap(),
        )
    }
    #[test]
    fn public_files_match_feed_catalog_and_checksum() {
        let (raw, body) = fixture();
        validate(&raw, &body).unwrap();
        let feeds = catalog().unwrap();
        let manifest: Manifest = serde_json::from_slice(&raw).unwrap();
        assert_eq!(feeds.len(), manifest.feeds.len());
        for (f, r) in feeds.iter().zip(manifest.feeds) {
            assert_eq!(f.url, r.feed.url);
        }
    }
    #[test]
    fn corrupt_checksum_duplicate_and_forged_source_fail() {
        let (raw, mut body) = fixture();
        body.push(b' ');
        assert!(validate(&raw, &body).is_err());
        body.pop();
        let mut manifest: Manifest = serde_json::from_slice(&raw).unwrap();
        for f in &mut manifest.feeds {
            f.feed.source = "Unknown".into()
        }
        assert!(validate(&serde_json::to_vec(&manifest).unwrap(), &body).is_err());
        let duplicate = body.split(|&b| b == b'\n').next().unwrap().to_owned();
        body.extend(duplicate);
        assert!(read_rows(&body, manifest.start, manifest.end_exclusive).is_err());
    }
    #[test]
    fn snapshot_cutoff_and_edition_boundaries_are_enforced() {
        let (raw, body) = fixture();
        let mut manifest: Manifest = serde_json::from_slice(&raw).unwrap();
        let rows = read_rows(&body, manifest.start, manifest.end_exclusive).unwrap();
        manifest.end_exclusive = rows[0].published;
        assert!(validate(&serde_json::to_vec(&manifest).unwrap(), &body).is_err());
        manifest.end_exclusive = window().1 + chrono::Duration::seconds(1);
        assert!(validate(&serde_json::to_vec(&manifest).unwrap(), &body).is_err());
        manifest.end_exclusive = window().0;
        assert!(validate(&serde_json::to_vec(&manifest).unwrap(), &body).is_err());
    }
    #[test]
    fn unknown_revision_does_not_trigger_a_request() {
        assert!(pull(Path::new("."), "invalid/revision").is_err());
    }
}
