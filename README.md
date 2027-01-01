# Nhịp Sáng · Bản tin theo ngày

[**Đọc bản tin**](https://shirmtry.github.io/nhip-sang-2026-12-31/) · [**Dataset trên Hugging Face**](https://huggingface.co/datasets/SHIRMTRY/nhip-sang-2026-12-31) · [Danh sách bản ngày](docs/editions.json) · [Các kênh RSS](feeds.tsv)

Nhịp Sáng gom những bài có **giờ đăng trong ngày đã chọn theo giờ Việt Nam (UTC+7)**, tới mốc bắt đầu lượt quét gần nhất. Mỗi ngày có JSONL và manifest riêng; `end_exclusive` ghi chính xác mốc giờ đăng được nhận. Website mở bản mới nhất và cho chọn ngày hoặc dùng liên kết `?date=YYYY-MM-DD`.

| Bản ngày | Dữ liệu | Thông tin lượt quét |
|---|---|---|
| [31/12/2026](https://shirmtry.github.io/nhip-sang-2026-12-31/?date=2026-12-31) | [JSONL gốc](docs/data/news.jsonl) | [Manifest](docs/data/manifest.json) |
| [01/01/2027](https://shirmtry.github.io/nhip-sang-2026-12-31/?date=2027-01-01) | [JSONL](docs/data/2027-01-01/news.jsonl) | [Manifest](docs/data/2027-01-01/manifest.json) |
| [02/01/2027](https://shirmtry.github.io/nhip-sang-2026-12-31/?date=2027-01-02) | [JSONL](docs/data/2027-01-02/news.jsonl) | [Manifest](docs/data/2027-01-02/manifest.json) |

Tìm không dấu, kết hợp chủ đề, nguồn, ngôn ngữ và giờ đăng. CSV xuất toàn bộ bài khớp bộ lọc. Danh sách đã lưu nằm trong trình duyệt; liên kết chia sẻ giữ ngày cùng các bộ lọc. Nội dung bài gốc mở ở trang nhà xuất bản. Bản 31/12 giữ câu chuyện giao thừa, 12 tuyển chọn và đồng hồ so sánh giờ đón năm mới.

## Tải bản đã lưu bằng Rust

Cài Rust stable có Cargo. Tải dữ liệu công khai không cần tài khoản hoặc token.

~~~sh
git clone https://github.com/shirmtry/nhip-sang-2026-12-31.git
cd nhip-sang-2026-12-31
cargo run --locked -- pull .cache/2027-01-01 --date 2027-01-01
cargo run --locked -- verify .cache/2027-01-01
cargo run --locked -- pull .cache/2027-01-02 --date 2027-01-02
cargo run --locked -- verify .cache/2027-01-02
~~~

Lệnh `pull [DIR] [HF_REVISION] --date YYYY-MM-DD` ghim một commit Hugging Face rồi tải JSONL và manifest cùng phiên bản. Trình xác thực kiểm tra SHA-256, khung giờ, nguồn, mã bài và thứ tự trước khi ghi. `verify [DIR]` đọc ngày từ manifest nên kiểm tra được mọi bản.

Không truyền `--date` cho `pull` để tải bản gốc 31/12/2026. Bản gốc giữ đường dẫn Hub `data/news.jsonl` và `manifest.json`; bản mới nằm trong `data/YYYY-MM-DD/`. Để lấy lại lần phát hành đầu gồm 155 bài:

~~~sh
cargo run --locked -- pull .cache/first d13c3ba1b692460dc254e637dd99c2926a66d130
cargo run --locked -- verify .cache/first
~~~

Có thể thêm mã commit 40 ký tự của **dataset** sau thư mục để tải đúng một phiên bản của ngày mới, ví dụ `pull .cache/pinned COMMIT_ID --date 2027-01-01`. [Lịch sử Hub](https://huggingface.co/datasets/SHIRMTRY/nhip-sang-2026-12-31/commits/main) và lịch sử GitHub dùng mã commit khác nhau.

## Thu thập RSS cho từng ngày

~~~sh
cargo run --locked -- fetch docs/data/2027-01-01 --date 2027-01-01
cargo run --locked -- fetch docs/data/2027-01-02 --date 2027-01-02
cargo run --locked -- verify docs/data/2027-01-01
cargo run --locked -- verify docs/data/2027-01-02
~~~

`fetch [DIR] --date YYYY-MM-DD` đọc các kênh trong `feeds.tsv`, tối đa sáu yêu cầu đồng thời, mỗi máy chủ một yêu cầu trong mỗi đợt và nghỉ một giây giữa các đợt. Chạy lần lượt khi thu nhiều ngày để giảm nguy cơ bị nguồn giới hạn truy cập. Ngày được hiểu theo UTC+7. Mỗi lượt lấy bài từ 00:00 ngày chọn tới mốc quét chung, tối đa trước 00:00 ngày kế tiếp. Ví dụ ngày 01/01/2027 tương ứng từ **17:00 UTC ngày 31/12/2026 đến trước 17:00 UTC ngày 01/01/2027**; ngày 02/01 tương ứng 17:00 UTC ngày 01/01 đến trước 17:00 UTC ngày 02/01.

Nếu thư mục đích đã có bản hợp lệ của cùng ngày, lệnh gộp theo URL, giữ tiêu đề và lần thấy đầu tiên. Dùng thư mục riêng cho từng ngày. Bản gốc tại `docs/data` tiếp tục là ngày 31/12/2026. Không có dữ liệu hoặc dưới một nửa số kênh phản hồi hợp lệ thì lệnh báo lỗi và giữ bản cũ.

**Thu hồi cứu phụ thuộc những mục còn trong RSS tại lúc quét.** Ngày 01/01 được quét vào ngày 02/01 có thể thiếu bài đã trôi khỏi kênh; một ngày đã kết thúc không đồng nghĩa đã thu đầy đủ. Khi nguồn không còn mục phù hợp, dùng `pull` để lấy bản đã lưu. Website hiển thị bản lưu; mở trang không tự chạy crawler.

`docs/editions.json` liệt kê `{date, path}` của từng bản và trường `latest`. Chỉ thêm ngày sau khi đã thu thập và xác thực thành công. `path` tính từ thư mục `docs/`: `data` cho bản gốc, `data/YYYY-MM-DD` cho bản mới.

## Dữ liệu và giới hạn

| Trường JSONL | Ý nghĩa |
|---|---|
| `id` | 16 ký tự đầu của SHA-256 tính trên URL chuẩn hóa |
| `title`, `url` | Tiêu đề khi thấy lần đầu, liên kết HTTPS đã bỏ fragment và một số tham số theo dõi |
| `source`, `feed` | Nhà xuất bản và địa chỉ RSS |
| `lang`, `topic` | Ngôn ngữ và chuyên mục của kênh đầu tiên khớp bài |
| `published`, `first_seen` | Giờ đăng và lần đầu trình thu thập thấy URL, ISO 8601 theo UTC+7 |
| `assumed_tz` | Đúng khi giờ của Tuổi Trẻ thiếu múi giờ và được hiểu là UTC+7 |

Manifest ghi khung giờ đăng (`start`, `end_exclusive`), kết thúc quét (`fetched_at`), tổng bài, số URL mới, SHA-256 và kết quả từng kênh. Số mục trong RSS có thể khác số URL sau khi gộp. Lần đầu thu thập từng bài nằm trong `first_seen`; không nhầm thời điểm đó với giờ đăng hoặc thời điểm sự kiện xảy ra.

Bản lưu có thể thiếu tin do bộ nhớ đệm, giới hạn độ dài kênh hoặc bài đã rút. Nhiều URL có thể kể cùng một sự kiện. Tiêu đề có thể gồm bình luận, thông cáo và tin tài trợ; chưa kiểm chứng độc lập từng bài. Phân bố nguồn phản ánh danh sách kênh đã chọn.

## Kiểm tra và phát hành

~~~sh
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
python tools/publish.py --card-out .cache/dataset-card.md
~~~

`publish.py` mặc định chỉ kiểm tra tại chỗ: gọi trình xác thực Rust cho mọi bản trong catalog, đối chiếu ngày/SHA-256/số bài và tạo thẻ dataset từ manifest thực tế. `--card-out` lưu thẻ để xem trước. Chỉ khi có `--publish`, script mới dùng SDK Python `huggingface_hub` để gửi các bản, catalog, danh sách kênh và thẻ mô tả trong **một commit** tới dataset hiện có. Cấu hình Hub `default` giữ bản gốc; ngày mới có cấu hình riêng tên `YYYY-MM-DD`.

~~~sh
python tools/publish.py --publish
~~~

Kiểm thử trình duyệt dùng Node.js và Playwright Core 1.66.1, với Chromium, Firefox và WebKit tương ứng:

~~~sh
npm install --no-save --no-package-lock playwright-core@1.66.1
npx playwright-core install chromium firefox webkit
node tests/browser.cjs
node tests/browser.cjs https://shirmtry.github.io/nhip-sang-2026-12-31/
~~~

GitHub Pages phục vụ `docs/` trên nhánh `main`. Xem tại máy bằng `python -m http.server 8000 --bind 127.0.0.1 --directory docs`, rồi mở [localhost](http://127.0.0.1:8000/). Trang tải dữ liệu qua HTTP và dùng phông chữ cục bộ.

Chỉ mục lưu siêu dữ liệu và đường dẫn. Quyền đối với tiêu đề, ảnh và bài viết gốc thuộc nhà xuất bản. Tranh đảo san hô là minh họa SVG. Phông [Inter](docs/fonts/inter-OFL.txt) và [Lora](docs/fonts/lora-OFL.txt) kèm giấy phép SIL Open Font License.
