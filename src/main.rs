//! Fetch an edition from the configured RSS sources or retrieve its public HF release.
mod feed;

use chrono::{DateTime, FixedOffset, NaiveDate, TimeZone, Timelike, Utc};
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
    edition_window(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()).unwrap()
}
fn edition_window(date: NaiveDate) -> Result<(Stamp, Stamp)> {
    let start = vn()
        .from_local_datetime(&date.and_hms_opt(0, 0, 0).ok_or("invalid edition date")?)
        .single()
        .ok_or("edition date out of range")?;
    let end = start
        .checked_add_signed(chrono::Duration::days(1))
        .ok_or("edition end out of range")?;
    Ok((start, end))
}
fn parse_date(value: &str) -> Result<NaiveDate> {
    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| "expected a valid edition date in YYYY-MM-DD format")?;
    if date.format("%Y-%m-%d").to_string() != value {
        return Err("expected a valid edition date in YYYY-MM-DD format".into());
    }
    edition_window(date)?;
    Ok(date)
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
fn merge_rows(raw: &[u8], body: &[u8], start: Stamp, end: Stamp) -> Result<Vec<Item>> {
    validate(raw, body)?;
    require_edition(raw, start.date_naive())?;
    read_rows(body, start, end)
}
fn feed_batches(feeds: &[Feed]) -> Result<Vec<Vec<usize>>> {
    let hosts = feeds
        .iter()
        .map(|feed| {
            url::Url::parse(&feed.url)?
                .host_str()
                .map(str::to_owned)
                .ok_or_else(|| "feed URL has no host".into())
        })
        .collect::<Result<Vec<String>>>()?;
    let mut pending = (0..feeds.len()).collect::<Vec<_>>();
    let mut batches = vec![];
    while !pending.is_empty() {
        let mut used = HashSet::new();
        let mut batch = vec![];
        pending.retain(|&index| {
            if batch.len() < 6 && used.insert(hosts[index].as_str()) {
                batch.push(index);
                false
            } else {
                true
            }
        });
        batches.push(batch);
    }
    Ok(batches)
}
fn merge_collected(
    mut completed: Vec<(usize, Report, Vec<Item>)>,
    map: &mut BTreeMap<String, Item>,
) -> Vec<Report> {
    completed.sort_by_key(|(index, _, _)| *index);
    let mut reports = vec![];
    for (_, report, items) in completed {
        for item in items {
            map.entry(item.id.clone()).or_insert(item);
        }
        reports.push(report);
    }
    reports
}
fn fetch(dir: &Path, date: NaiveDate) -> Result<()> {
    let (start, day_end) = edition_window(date)?;
    // Freeze one cutoff for all feeds, including the current second.
    let end_exclusive = day_end.min(now() + chrono::Duration::seconds(1));
    if end_exclusive <= start {
        return Err("edition date has not started".into());
    }
    let feeds = catalog()?;
    let mut map = BTreeMap::new();
    let path = dir.join("news.jsonl");
    if path.try_exists()? {
        let raw = fs::read(dir.join("manifest.json"))?;
        let body = fs::read(path)?;
        for item in merge_rows(&raw, &body, start, end_exclusive)? {
            map.insert(item.id.clone(), item);
        }
    }
    let before = map.len();
    let mut completed = vec![];
    let client = agent();
    // Limit each host to one request per batch and pause before the next batch.
    for (batch_number, group) in feed_batches(&feeds)?.iter().enumerate() {
        if batch_number > 0 {
            thread::sleep(Duration::from_secs(1));
        }
        let workers: Vec<_> = group
            .iter()
            .map(|&index| {
                let feed = feeds[index].clone();
                let client = client.clone();
                thread::spawn(move || {
                    let (report, items) = collect(&client, feed, start, end_exclusive);
                    (index, report, items)
                })
            })
            .collect();
        for worker in workers {
            let (index, report, items) = worker.join().map_err(|_| "feed worker failed")?;
            println!(
                "{:>3} {} {} {}",
                report.in_window, report.status, report.feed.source, report.feed.topic
            );
            completed.push((index, report, items));
        }
    }
    // Catalog precedence remains stable even though requests were interleaved.
    let reports = merge_collected(completed, &mut map);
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
    let (start, day_end) = edition_window(manifest.start.date_naive())?;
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
fn require_edition(raw: &[u8], date: NaiveDate) -> Result<()> {
    let manifest: Manifest = serde_json::from_slice(raw)?;
    if manifest.start != edition_window(date)?.0 {
        return Err(format!(
            "edition mismatch: expected {date}, found {}; use a separate directory for each date",
            manifest.start.date_naive()
        )
        .into());
    }
    Ok(())
}
fn release_paths(date: Option<NaiveDate>) -> (String, String) {
    match date {
        Some(date) if date != window().0.date_naive() => (
            format!("data/{date}/manifest.json"),
            format!("data/{date}/news.jsonl"),
        ),
        _ => ("manifest.json".into(), "data/news.jsonl".into()),
    }
}
fn pull(dir: &Path, revision: &str, date: Option<NaiveDate>) -> Result<()> {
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
    let (manifest_path, data_path) = release_paths(date);
    let raw = download(&client, &format!("{base}/{manifest_path}"))?;
    let body = download(&client, &format!("{base}/{data_path}"))?;
    validate(&raw, &body)?;
    require_edition(&raw, date.unwrap_or_else(|| window().0.date_naive()))?;
    fs::create_dir_all(dir)?;
    save(dir, "news.jsonl", &body)?;
    save(dir, "manifest.json", &raw)
}
fn date_args(args: &[String]) -> Result<(Vec<&str>, Option<NaiveDate>)> {
    let mut positionals = vec![];
    let mut date = None;
    let mut values = args.iter();
    while let Some(value) = values.next() {
        if value == "--date" {
            if date.is_some() {
                return Err("--date may only be supplied once".into());
            }
            date = Some(parse_date(
                values.next().ok_or("--date requires YYYY-MM-DD")?,
            )?);
        } else if value.starts_with('-') {
            return Err(format!("unknown option {value}").into());
        } else {
            positionals.push(value.as_str());
        }
    }
    Ok((positionals, date))
}
fn run(args: &[String]) -> Result<()> {
    let Some((command, rest)) = args.split_first() else {
        return Err("usage: nhip-sang fetch [DIR] [--date YYYY-MM-DD] | verify [DIR] | pull [DIR] [HF_REVISION] [--date YYYY-MM-DD]".into());
    };
    let (positionals, date) = date_args(rest)?;
    match command.as_str() {
        "fetch" if positionals.len() <= 1 => fetch(
            Path::new(positionals.first().copied().unwrap_or("docs/data")),
            date.unwrap_or_else(|| window().0.date_naive()),
        ),
        "verify" if positionals.len() <= 1 && date.is_none() => verify(Path::new(
            positionals.first().copied().unwrap_or("docs/data"),
        )),
        "pull" if positionals.len() <= 2 => pull(
            Path::new(positionals.first().copied().unwrap_or(".cache/hf")),
            positionals.get(1).copied().unwrap_or("main"),
            date,
        ),
        _ => Err("usage: nhip-sang fetch [DIR] [--date YYYY-MM-DD] | verify [DIR] | pull [DIR] [HF_REVISION] [--date YYYY-MM-DD]".into()),
    }
}
fn main() -> Result<()> {
    run(&env::args().skip(1).collect::<Vec<_>>())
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
        assert!(pull(Path::new("."), "invalid/revision", None).is_err());
    }
    #[test]
    fn later_editions_verify_and_reject_cross_day_merges() {
        let (raw, body) = fixture();
        let original: Manifest = serde_json::from_slice(&raw).unwrap();
        let original_start = original.start;
        for date in ["2027-01-01", "2027-01-02"] {
            let date = parse_date(date).unwrap();
            let (start, end) = edition_window(date).unwrap();
            assert!(merge_rows(&raw, &body, start, end).is_err());
            let mut manifest: Manifest = serde_json::from_slice(&raw).unwrap();
            let shift = start - original_start;
            manifest.start += shift;
            manifest.end_exclusive += shift;
            manifest.fetched_at += shift;
            for report in &mut manifest.feeds {
                report.checked_at += shift;
            }
            let mut shifted = vec![];
            for mut row in read_rows(&body, original.start, original.end_exclusive).unwrap() {
                row.published += shift;
                row.first_seen += shift;
                serde_json::to_writer(&mut shifted, &row).unwrap();
                shifted.push(b'\n');
            }
            manifest.sha256 = digest(&shifted);
            let shifted_raw = serde_json::to_vec(&manifest).unwrap();
            validate(&shifted_raw, &shifted).unwrap();
            require_edition(&shifted_raw, date).unwrap();
            assert_eq!(
                merge_rows(&shifted_raw, &shifted, start, end)
                    .unwrap()
                    .len(),
                original.count
            );
            assert!(require_edition(&shifted_raw, original_start.date_naive()).is_err());
            manifest.start += chrono::Duration::seconds(1);
            assert!(validate(&serde_json::to_vec(&manifest).unwrap(), &shifted).is_err());
        }
    }
    #[test]
    fn date_options_are_strict_and_do_not_change_legacy_release_paths() {
        let date = parse_date("2027-01-01").unwrap();
        let args = ["output", "--date", "2027-01-01", "main"].map(String::from);
        assert_eq!(
            date_args(&args).unwrap(),
            (vec!["output", "main"], Some(date))
        );
        assert_eq!(
            release_paths(None),
            ("manifest.json".into(), "data/news.jsonl".into())
        );
        assert_eq!(
            release_paths(Some(parse_date("2026-12-31").unwrap())),
            release_paths(None)
        );
        assert_eq!(
            release_paths(Some(date)),
            (
                "data/2027-01-01/manifest.json".into(),
                "data/2027-01-01/news.jsonl".into()
            )
        );
        for value in [
            "2027-1-01",
            "2027-01-1",
            "2027-02-29",
            "01/01/2027",
            "2027-01-01T00:00:00+07:00",
        ] {
            assert!(parse_date(value).is_err(), "{value}");
        }
        for args in [
            vec!["--date"],
            vec!["--date", "invalid"],
            vec!["--date", "2027-01-01", "--date", "2027-01-02"],
            vec!["--unknown"],
        ] {
            assert!(date_args(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_err());
        }
        for args in [
            vec!["verify", "--date", "2027-01-01"],
            vec!["fetch", "a", "b"],
            vec!["pull", "a", "main", "extra"],
        ] {
            assert!(run(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_err());
        }
    }
    #[test]
    fn a_future_edition_fails_before_reading_or_writing_files() {
        let future = now().date_naive() + chrono::Duration::days(2);
        let error = fetch(Path::new("unused-future-edition"), future).unwrap_err();
        assert_eq!(error.to_string(), "edition date has not started");
    }
    #[test]
    fn scheduled_fetches_limit_hosts_and_preserve_catalog_precedence() {
        let feeds = catalog().unwrap();
        let batches = feed_batches(&feeds).unwrap();
        let mut indices = vec![];
        for batch in &batches {
            assert!(!batch.is_empty() && batch.len() <= 6);
            let hosts = batch
                .iter()
                .map(|&index| {
                    url::Url::parse(&feeds[index].url)
                        .unwrap()
                        .host_str()
                        .unwrap()
                        .to_owned()
                })
                .collect::<HashSet<_>>();
            assert_eq!(hosts.len(), batch.len());
            indices.extend(batch.iter().copied());
        }
        indices.sort_unstable();
        assert_eq!(indices, (0..feeds.len()).collect::<Vec<_>>());

        let (raw, body) = fixture();
        let manifest: Manifest = serde_json::from_slice(&raw).unwrap();
        let row = read_rows(&body, manifest.start, manifest.end_exclusive)
            .unwrap()
            .remove(0);
        let completed = feeds
            .iter()
            .enumerate()
            .rev()
            .map(|(index, feed)| {
                let mut duplicate = row.clone();
                duplicate.source.clone_from(&feed.source);
                duplicate.topic.clone_from(&feed.topic);
                duplicate.lang.clone_from(&feed.lang);
                duplicate.feed.clone_from(&feed.url);
                (
                    index,
                    Report {
                        feed: feed.clone(),
                        checked_at: manifest.fetched_at,
                        status: "ok".into(),
                        total: 1,
                        invalid: 0,
                        in_window: 1,
                    },
                    vec![duplicate],
                )
            })
            .collect();
        let mut map = BTreeMap::new();
        let reports = merge_collected(completed, &mut map);
        assert_eq!(map.len(), 1);
        assert_eq!(map[&row.id].feed, feeds[0].url);
        assert_eq!(map[&row.id].topic, feeds[0].topic);
        assert!(
            reports
                .iter()
                .zip(&feeds)
                .all(|(report, feed)| report.feed.url == feed.url)
        );
    }
}
