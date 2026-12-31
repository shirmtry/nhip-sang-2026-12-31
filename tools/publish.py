"""Upload an already verified edition using the official Hugging Face Hub client."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
from huggingface_hub import CommitOperationAdd, HfApi

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / 'docs' / 'data'
REPO = 'SHIRMTRY/nhip-sang-2026-12-31'
CODE = 'https://github.com/shirmtry/nhip-sang-2026-12-31'
SITE = 'https://shirmtry.github.io/nhip-sang-2026-12-31/'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--publish', action='store_true', help='Upload files to the public dataset')
    args = parser.parse_args()
    metadata = (DATA / 'manifest.json').read_bytes()
    manifest = json.loads(metadata)
    data = (DATA / 'news.jsonl').read_bytes()
    rows = [json.loads(line) for line in data.splitlines()]
    if hashlib.sha256(data).hexdigest() != manifest['sha256'] or len(rows) != manifest['count']:
        raise ValueError('Snapshot mismatch. Run cargo run --locked -- verify.')
    counts = Counter(row['source'] for row in rows)
    stats = '\n'.join(f'| {name} | {total} |' for name, total in counts.most_common())
    checks = manifest['feeds']
    stamp = manifest['fetched_at']
    cutoff = manifest['end_exclusive']
    size = 'n<1K' if len(rows) < 1000 else '1K<n<10K'
    card = f'''---
pretty_name: Nhịp Sáng · 31/12/2026
language: [vi, en]
size_categories: [{size}]
tags: [rss, news, vietnam, rust, metadata]
configs:
- config_name: default
  data_files:
  - split: train
    path: data/news.jsonl
---
# Nhịp Sáng · 31/12/2026

[Đọc bản tin]({SITE}) · [Mã Rust và kiểm thử]({CODE}) · [Lịch sử phiên bản](https://huggingface.co/datasets/{REPO}/commits/main)

**{len(rows)} liên kết** thuộc {len(counts)} nguồn và {len(set(row['topic'] for row in rows))} chủ đề. Lượt quét gần nhất lúc **{stamp}**, đọc được {sum(f['status']=='ok' for f in checks)}/{len(checks)} kênh. Giờ Việt Nam (UTC+7).

| Nguồn | Số bài |
|---|---:|
{stats}

## Phạm vi và cách đọc

- Giờ **đăng bài** thuộc khoảng từ {manifest['start']} đến trước {cutoff}. Mỗi lượt quét chốt một mốc giờ chung khi bắt đầu; giữ các URL đã thấy từ những lượt trước. Sự kiện được kể có thể diễn ra vào ngày khác. Quét hồi cứu lần đầu lúc {min(r['first_seen'] for r in rows)[11:19]} theo UTC+7.
- Mỗi dòng JSON là một URL duy nhất. Các báo có thể viết về cùng sự kiện. Kênh RSS có thể lưu đệm, bỏ bài, đưa tin tài trợ hoặc thay đổi về sau. Dữ liệu giữ tiêu đề ở lần gặp đầu tiên, chưa kiểm chứng độc lập từng tin.
- Chỉ mục chủ yếu bằng tiếng Việt, có một số nguồn tiếng Anh. Phân bố phản ánh các kênh đã chọn, không đại diện cho mức độ quan trọng hay toàn bộ báo chí trong ngày.
- Giữ nguyên quyền của nhà xuất bản với tiêu đề và bài gốc. Chỉ chia sẻ siêu dữ liệu, không kèm toàn văn, ảnh hay bình luận. Hãy xem điều khoản của từng nguồn khi sử dụng lại.

## Các trường trong `data/news.jsonl`

| Trường | Ý nghĩa |
|---|---|
| id | 16 ký tự hexa đầu của SHA-256 tính từ URL đã chuẩn hóa |
| title, url | Tiêu đề RSS đã xử lý khoảng trắng và liên kết gốc đã bỏ tham số theo dõi phổ biến |
| source, feed | Tên nhà xuất bản và địa chỉ kênh RSS |
| lang, topic | Mã ngôn ngữ và chủ đề theo kênh đầu tiên |
| published | Giờ đăng ISO 8601 quy về UTC+7 |
| first_seen | Lần đầu trình thu thập đọc được mục này |
| assumed_tz | true nếu kênh Tuổi Trẻ thiếu múi giờ, được diễn giải theo giờ Việt Nam |

## Tải bằng Rust

```sh
git clone {CODE}.git
cd nhip-sang-2026-12-31
cargo run --locked -- pull .cache/hf
cargo run --locked -- verify .cache/hf
```

Có thể thêm mã commit 40 ký tự của **dataset** vào sau thư mục ở lệnh `pull` để tải đúng một phiên bản. Tệp `manifest.json` ghi giờ quét, tình trạng từng kênh và tổng kiểm SHA-256 của JSONL.

**SHA-256** `{manifest['sha256']}`
'''
    print(stamp, len(rows), manifest['sha256'])
    if args.publish:
        files = {'README.md': card.encode(), 'manifest.json': metadata, 'data/news.jsonl': data,
                 'feeds.tsv': (ROOT / 'feeds.tsv').read_bytes()}
        result = HfApi().create_commit(repo_id=REPO, repo_type='dataset',
            commit_message=f'{stamp[11:19]} UTC+7 · {len(rows)} articles · {len(counts)} publishers',
            operations=[CommitOperationAdd(path_in_repo=k, path_or_fileobj=v) for k,v in files.items()])
        print(result.oid)


if __name__ == '__main__':
    main()
