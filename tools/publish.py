"""Verify every listed edition; optionally publish all snapshots in one Hub commit."""
import argparse
from collections import Counter
from datetime import date
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / 'docs'
LEGACY = '2026-12-31'
REPO = 'SHIRMTRY/nhip-sang-2026-12-31'
CODE = 'https://github.com/shirmtry/nhip-sang-2026-12-31'
SITE = 'https://shirmtry.github.io/nhip-sang-2026-12-31/'


def read_editions():
    catalog_bytes = (DOCS / 'editions.json').read_bytes()
    catalog = json.loads(catalog_bytes)
    entries = catalog['editions']
    if not entries or not isinstance(entries, list):
        raise ValueError('Edition catalog must contain a nonempty editions list.')
    cargo_home = Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo'))
    cargo = shutil.which('cargo') or str(cargo_home / 'bin' / ('cargo.exe' if os.name == 'nt' else 'cargo'))
    snapshots = []
    seen = set()
    for entry in entries:
        day = entry['date']
        if date.fromisoformat(day).isoformat() != day or day in seen:
            raise ValueError(f'Invalid or duplicate edition date: {day}')
        seen.add(day)
        expected = 'data' if day == LEGACY else f'data/{day}'
        if entry['path'] != expected:
            raise ValueError(f'Unexpected edition path for {day}: {entry["path"]}')
        directory = DOCS / expected
        subprocess.run(
            [cargo, 'run', '--quiet', '--locked', '--', 'verify', str(directory)],
            cwd=ROOT, check=True,
        )
        metadata = (directory / 'manifest.json').read_bytes()
        body = (directory / 'news.jsonl').read_bytes()
        manifest = json.loads(metadata)
        rows = [json.loads(line) for line in body.splitlines()]
        if (manifest['start'] != f'{day}T00:00:00+07:00'
                or hashlib.sha256(body).hexdigest() != manifest['sha256']
                or len(rows) != manifest['count']):
            raise ValueError(f'Snapshot does not match its catalog entry: {day}')
        snapshots.append({
            'date': day, 'manifest': manifest, 'metadata': metadata,
            'body': body, 'rows': rows,
        })
    if LEGACY not in seen or catalog['latest'] not in seen:
        raise ValueError('Catalog must include the original edition and the latest edition.')
    if catalog['latest'] != max(seen):
        raise ValueError('Catalog latest must be its most recent date.')
    return catalog_bytes, catalog, sorted(snapshots, key=lambda item: item['date'])


def display_date(day):
    return date.fromisoformat(day).strftime('%d/%m/%Y')


def make_card(catalog, snapshots):
    total = sum(len(snapshot['rows']) for snapshot in snapshots)
    size = next((label for limit, label in [
        (1000, 'n<1K'), (10000, '1K<n<10K'), (100000, '10K<n<100K'),
        (1000000, '100K<n<1M'),
    ] if total < limit), '1M<n<10M')
    configs = ['''- config_name: default
  data_files:
  - split: train
    path: data/news.jsonl''']
    for snapshot in snapshots:
        day = snapshot['date']
        if day != LEGACY:
            configs.append(f'''- config_name: "{day}"
  data_files:
  - split: train
    path: data/{day}/news.jsonl''')
    table = []
    details = []
    for snapshot in snapshots:
        day = snapshot['date']
        manifest, rows = snapshot['manifest'], snapshot['rows']
        checks = manifest['feeds']
        sources = Counter(row['source'] for row in rows)
        config = 'default' if day == LEGACY else day
        remote_manifest = 'manifest.json' if day == LEGACY else f'data/{day}/manifest.json'
        table.append(
            f'| [{display_date(day)}]({SITE}?date={day}) | `{config}` | {len(rows)} | '
            f'{len(sources)} | {manifest["end_exclusive"]} | {manifest["fetched_at"]} |'
        )
        details.append(f'''### {display_date(day)}

- Khoảng giờ đăng: từ `{manifest["start"]}` đến trước `{manifest["end_exclusive"]}`.
- Lần đầu thu thập: `{min(row["first_seen"] for row in rows)}`; lượt kiểm tra gần nhất đọc được {sum(feed["status"] == "ok" for feed in checks)}/{len(checks)} kênh.
- Manifest: `{remote_manifest}`. SHA-256 JSONL: `{manifest["sha256"]}`.
''')
    configs_text = chr(10).join(configs)
    table_text = chr(10).join(table)
    detail_text = chr(10).join(details)
    first, last = display_date(snapshots[0]['date']), display_date(snapshots[-1]['date'])
    title = first if first == last else f'{first} – {last}'
    return f'''---
pretty_name: Nhịp Sáng · {title}
language: [vi, en]
size_categories: [{size}]
tags: [rss, news, vietnam, rust, metadata]
configs:
{configs_text}
---
# Nhịp Sáng · {title}

[Đọc bản tin]({SITE}) · [Mã Rust và kiểm thử]({CODE}) · [Lịch sử phiên bản](https://huggingface.co/datasets/{REPO}/commits/main)

**{len(snapshots)} bản theo ngày, {total} liên kết**. Bản mới nhất: **{display_date(catalog['latest'])}**. Tất cả mốc giờ theo giờ Việt Nam (UTC+7). Số bài phản ánh các URL đã thu thập được, không phải toàn bộ tin xuất bản trong ngày.

| Ngày | Cấu hình dataset | Số bài | Số nguồn | Giờ đăng trước mốc | Kết thúc quét |
|---|---|---:|---:|---|---|
{table_text}

`default` giữ bản 31/12/2026 tại `data/news.jsonl` và `manifest.json`. Các cấu hình ngày mới dùng `data/YYYY-MM-DD/news.jsonl` cùng manifest trong thư mục đó. `editions.json` liệt kê các bản; `path` là thư mục dữ liệu, riêng manifest của bản gốc nằm ở root để giữ tương thích.

## Phạm vi và cách đọc

- Mỗi lượt quét chốt một mốc giờ chung; giờ **đăng bài** phải thuộc ngày đã chọn và trước mốc đó. Sự kiện được kể có thể diễn ra vào ngày khác.
- Các bản ngày cũ được thu hồi cứu từ những mục còn trong RSS khi quét. RSS có thể lưu đệm, giới hạn độ dài, bỏ bài hoặc thay đổi; không thể coi một ngày đã qua là đã thu thập đầy đủ.
- Mỗi dòng là một URL duy nhất trong bản ngày đó. Tiêu đề giữ theo lần đầu gặp; các báo có thể cùng kể một sự kiện. Chưa kiểm chứng độc lập từng tin. Chỉ mục có thể gồm bình luận, thông cáo và tin tài trợ.
- Dữ liệu gồm siêu dữ liệu và liên kết, không kèm toàn văn hoặc ảnh. Quyền đối với tiêu đề và bài gốc thuộc nhà xuất bản. Phân bố nguồn phản ánh danh sách kênh đã chọn.

{detail_text}
## Các trường JSONL

| Trường | Ý nghĩa |
|---|---|
| id | 16 ký tự hexa đầu của SHA-256 trên URL chuẩn hóa |
| title, url | Tiêu đề RSS ở lần gặp đầu và liên kết HTTPS đã bỏ tham số theo dõi phổ biến |
| source, feed | Tên nhà xuất bản và địa chỉ RSS |
| lang, topic | Ngôn ngữ và chuyên mục theo kênh đầu tiên khớp bài |
| published, first_seen | Giờ đăng và lần đầu thu thập, ISO 8601 theo UTC+7 |
| assumed_tz | true khi giờ Tuổi Trẻ thiếu múi giờ và được hiểu là UTC+7 |

## Tải và xác thực bằng Rust

```sh
git clone {CODE}.git
cd nhip-sang-2026-12-31
cargo run --locked -- pull .cache/hf --date {catalog['latest']}
cargo run --locked -- verify .cache/hf
```

Không truyền `--date` để tải bản gốc 31/12/2026. Có thể thêm mã commit 40 ký tự của **dataset** sau thư mục, trước `--date`, để tải đúng một phiên bản. `pull` ghim một commit Hub, kiểm tra SHA-256, khung giờ và metadata bằng Rust trước khi lưu.
'''.encode('utf-8')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--publish', action='store_true', help='Upload all verified editions to the public dataset')
    parser.add_argument('--card-out', type=Path, help='Write the generated dataset README for local review')
    args = parser.parse_args()
    catalog_bytes, catalog, snapshots = read_editions()
    card = make_card(catalog, snapshots)
    if args.card_out:
        args.card_out.parent.mkdir(parents=True, exist_ok=True)
        args.card_out.write_bytes(card)
    files = {'README.md': card, 'editions.json': catalog_bytes,
             'feeds.tsv': (ROOT / 'feeds.tsv').read_bytes()}
    for snapshot in snapshots:
        day = snapshot['date']
        prefix = 'data' if day == LEGACY else f'data/{day}'
        metadata_path = 'manifest.json' if day == LEGACY else f'{prefix}/manifest.json'
        files[metadata_path] = snapshot['metadata']
        files[f'{prefix}/news.jsonl'] = snapshot['body']
        manifest = snapshot['manifest']
        print(day, manifest['count'], manifest['fetched_at'], manifest['sha256'])
    if not args.publish:
        print(f'Dry run: verified {len(snapshots)} editions; {len(files)} files ready. No upload.')
        return
    from huggingface_hub import CommitOperationAdd, HfApi
    result = HfApi().create_commit(
        repo_id=REPO, repo_type='dataset',
        commit_message=f'Update {len(snapshots)} verified editions through {catalog["latest"]} (UTC+7)',
        operations=[CommitOperationAdd(path_in_repo=name, path_or_fileobj=body)
                    for name, body in files.items()],
    )
    print(result.oid)


if __name__ == '__main__':
    main()
