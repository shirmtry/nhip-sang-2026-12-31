# Nhịp Sáng · 31/12/2026

[**Đọc bản tin**](https://shirmtry.github.io/nhip-sang-2026-12-31/) · [**Dataset trên Hugging Face**](https://huggingface.co/datasets/SHIRMTRY/nhip-sang-2026-12-31) · [JSONL](docs/data/news.jsonl) · [Thông tin bản lưu](docs/data/manifest.json) · [Các kênh RSS](feeds.tsv)

Nhịp Sáng gom những bài có **giờ đăng từ 00:00 ngày 31/12/2026 tới mốc bắt đầu lượt quét mới nhất theo UTC+7**, tối đa hết ngày 31/12. Mốc giờ cụ thể nằm trong `end_exclusive` của manifest và hiển thị trên website. Bản tin có một câu chuyện mở đầu, 12 bài tuyển chọn, đồng hồ tương tác so sánh giờ giao thừa và chỉ mục từ 55 kênh của 10 nhà xuất bản.

- [Chuyện giao thừa](https://shirmtry.github.io/nhip-sang-2026-12-31/?q=giao+thua#dong-tin) · [Công nghệ](https://shirmtry.github.io/nhip-sang-2026-12-31/?topic=C%C3%B4ng+ngh%E1%BB%87#dong-tin) · [NASA](https://shirmtry.github.io/nhip-sang-2026-12-31/?source=NASA#dong-tin) · [Tin lúc 0 giờ](https://shirmtry.github.io/nhip-sang-2026-12-31/?hour=0#dong-tin)
- Tìm không dấu, kết hợp chủ đề, nguồn, ngôn ngữ và giờ đăng. CSV xuất những bài khớp bộ lọc, kể cả bài chưa mở rộng. JSONL chứa toàn bộ chỉ mục.
- Danh sách đã lưu nằm trong trình duyệt. Nút chia sẻ sao chép liên kết có bộ lọc và từ khóa tìm kiếm do bạn chọn. Nội dung bài gốc mở ở trang nhà xuất bản.

## Lấy dữ liệu bằng Rust

Cài Rust stable có Cargo. Bộ mã được kiểm tra với Rust 1.101.0. Tải dữ liệu công khai không cần tài khoản hoặc token.

~~~sh
git clone https://github.com/shirmtry/nhip-sang-2026-12-31.git
cd nhip-sang-2026-12-31
cargo run --locked -- pull .cache/hf
cargo run --locked -- verify .cache/hf
~~~

Lệnh `pull` tra mã commit của Hugging Face, tải JSONL và manifest ở đúng phiên bản đó, kiểm tra SHA-256, cửa sổ giờ, nguồn, mã bài và thứ tự rồi mới ghi ra đĩa. Để lấy lại bản đầu gồm 155 bài, dùng mã commit của **dataset** ở đối số cuối.

~~~sh
cargo run --locked -- pull .cache/first d13c3ba1b692460dc254e637dd99c2926a66d130
~~~

[Danh sách bản chụp trên Hub](https://huggingface.co/datasets/SHIRMTRY/nhip-sang-2026-12-31/commits/main) lưu cả những lần trước khi mở rộng danh sách kênh. Mã commit của Hub và GitHub khác nhau.

## Kiểm tra bản trong Git và thử đọc RSS

~~~sh
cargo run --locked -- verify
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked -- fetch .cache/rss
~~~

- `fetch` đọc các kênh khai báo trong `feeds.tsv`, tối đa sáu yêu cầu đồng thời. Nếu thư mục đích có dữ liệu hợp lệ, lệnh gộp theo URL và giữ lần thấy đầu tiên. Thư mục mặc định là `docs/data`.
- `fetch` chốt một mốc giờ chung khi bắt đầu, lấy bài từ đầu ngày 31/12/2026 tới mốc đó và giữ nguyên các bài đã thu thập; sau hết ngày chỉ nhận bài trước 00:00 ngày 01/01/2027. Có thể đọc, xác thực và gộp tiếp bản lưu buổi sáng cũ. RSS thay đổi liên tục, chạy lại sau ngày xuất bản có thể thu được ít bài hoặc không còn bài nào. Dùng `pull` để lấy bản đã lưu. Khi không có dữ liệu hoặc dưới một nửa số kênh phản hồi hợp lệ, trình thu thập sẽ báo lỗi và giữ bản cũ. Website hiển thị bản lưu, không tự chạy crawler khi mở trang.
- GitHub Pages phục vụ thư mục `docs/` trên nhánh `main`. Để xem trên máy, chạy `python -m http.server 8000 --bind 127.0.0.1 --directory docs` và mở [localhost](http://127.0.0.1:8000/). Trang đọc JSONL qua HTTP và dùng phông chữ cục bộ.

## Dữ liệu và giới hạn

Lượt thu thập đầu diễn ra khoảng **11:18 giờ Việt Nam**, đọc lại bài của cả buổi sáng có trong RSS. Thời điểm đăng có thể khác thời điểm xảy ra sự kiện. Bản lưu có thể thiếu tin do bộ nhớ đệm, giới hạn độ dài của kênh hoặc bài đã bị rút. Nhiều URL có thể cùng kể một sự kiện. Tiêu đề trong chỉ mục có thể bao gồm bài bình luận, thông cáo và tin tài trợ, chưa được kiểm chứng độc lập từng bài.

| Trường JSONL | Ý nghĩa |
|---|---|
| `id` | 16 ký tự đầu của SHA-256 tính trên URL chuẩn hóa |
| `title`, `url` | Tiêu đề khi thấy lần đầu, liên kết HTTPS đã bỏ fragment và một số tham số theo dõi |
| `source`, `feed` | Nhà xuất bản và địa chỉ RSS |
| `lang`, `topic` | Ngôn ngữ và chuyên mục của kênh đầu tiên khớp bài |
| `published`, `first_seen` | Giờ đăng và lần đầu trình thu thập thấy URL, ISO 8601 theo UTC+7 |
| `assumed_tz` | Đúng khi giờ của Tuổi Trẻ thiếu múi giờ và được hiểu là UTC+7 |

Manifest ghi khung giờ đăng bài (`start`, `end_exclusive`), lần kết thúc quét (`fetched_at`), số bài, số URL mới, SHA-256 và kết quả từng kênh. Tổng số mục trong từng kênh có thể khác số URL sau khi gộp. Mốc đầu ngày tương ứng 17:00 ngày 30/12 theo UTC; mốc cuối ngày là 17:00 ngày 31/12/2026 theo UTC.

## Kiểm thử giao diện và phát hành

Kiểm thử trình duyệt dùng Node.js và Playwright Core 1.66.1. Cài Chromium, Firefox và WebKit tương ứng trước khi chạy.

~~~sh
npm install --no-save --no-package-lock playwright-core@1.66.1
npx playwright-core install chromium firefox webkit
node tests/browser.cjs
node tests/browser.cjs https://shirmtry.github.io/nhip-sang-2026-12-31/
~~~

Phần lấy RSS, tải lại và xác thực dữ liệu viết bằng Rust. Tệp `tools/publish.py` dùng SDK `huggingface_hub` của Python để gửi tệp, thông tin kênh và thẻ mô tả trong một commit. Chạy không tham số chỉ kiểm tra tại chỗ. Người duy trì có quyền ghi dataset dùng `python tools/publish.py --publish` sau khi chạy `verify`. Không đưa thông tin đăng nhập vào mã nguồn.

Chỉ mục chỉ lưu siêu dữ liệu và đường dẫn. Quyền đối với tiêu đề, ảnh và bài viết gốc thuộc về nhà xuất bản. Tranh đảo san hô là minh họa SVG. Phông [Inter](docs/fonts/inter-OFL.txt) và [Lora](docs/fonts/lora-OFL.txt) đi kèm giấy phép SIL Open Font License.
