"use strict";
const byId = (id) => document.getElementById(id);
const icon = (name) =>
  '<svg aria-hidden="true" class="i"><use href="#' + name + '"/></svg>';
const escapeText = (text) =>
  String(text).replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
const fold = (s) =>
  s
    .toLowerCase()
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .replace(/đ/g, "d")
    .replace(/[^a-z0-9]+/g, " ")
    .trim();
const hhmm = (date) => date.slice(11, 16);
const pad = (n) => String(n).padStart(2, "0");
const picks = [
  [
    "2bd91669ae85cbf1",
    "Hàng không",
    "Từ mặt đất lên bầu trời, chuyến bay đầu của VT-H1",
    "Sau các cuộc thử nghiệm trên mặt đất, mẫu trực thăng do kỹ sư Viettel phát triển đã cất cánh lần đầu vào sáng 30/12.",
  ],
  [
    "7f54bf699954e808",
    "Không gian",
    "Vì sao NASA đếm ngược khi chưa có tàu Orion?",
    "Đội Artemis III dự kiến thử nạp nhiên liệu sớm nhất vào ngày 6/1/2027. Tên lửa lần này chỉ có tầng lõi và hai động cơ đẩy phụ.",
  ],
  [
    "fdd0cf63f874a78a",
    "Đời sống",
    "Từ một điều ước đến hộp nho bán đủ 12 quả",
    "Mỗi quả nho ứng với một tháng trong năm. Trào lưu đón giao thừa trên mạng khiến các cửa hàng đổi cách đóng gói ngay trước Tết Dương lịch.",
  ],
  [
    "073e5f11e7480841",
    "Ảnh Việt Nam",
    "Nha Trang dưới màn sương cuối năm",
    "Từ 5 giờ đến 7 giờ sáng 31/12, sương bao quanh tháp Trầm Hương và các tòa nhà ven biển. Xem bộ ảnh của Trần Anh Khoa trên Tuổi Trẻ.",
  ],
  [
    "1985e2ae4b289781",
    "Thể thao",
    "Ván cờ quyết định bởi những giây cuối",
    "Ediz Gurel gây sức ép rồi hết giờ ngay ở ván đầu. Carlsen thắng chung kết 2,5–0,5 tại Istanbul hôm 30/12 và có danh hiệu cờ chớp thế giới thứ 10.",
  ],
  [
    "1689f7b479e02a4f",
    "Ẩm thực",
    "Bánh đa đỏ Hải Phòng giữa Vancouver",
    "Từ nồi lẩu cua đồng đến đĩa nem cua, một quán trên đường Kingsway đưa món quê nhà đến với thực khách Canada.",
  ],
  [
    "40c2955b66df6b2a",
    "Công nghệ",
    "Khi công ty xếp hạng nhân viên theo số token",
    "Giữa cuộc đua dùng AI, liệu lượng dữ liệu xử lý có đo được hiệu quả công việc? Câu hỏi ấy mở đầu bài tổng kết thuật ngữ công nghệ 2026.",
  ],
  [
    "219103b81ca3cb94",
    "Phần cứng",
    "Chiếc cổng tròn còn sót lại sau thời USB",
    "Cổng PS/2 dành riêng cho bàn phím và chuột. Vì sao một số hãng vẫn chừa chỗ cho nó trên bo mạch chủ đời mới?",
  ],
  [
    "23e034195c41a907",
    "Khám phá",
    "Đi tìm máy bay, gặp con tàu chìm từ năm 1880",
    "Nhóm tìm kiếm ở hồ Thượng bắt gặp một xác tàu năm 2025. Sau khi dùng thiết bị lặn để nhận diện, họ mới công bố tên con tàu gỗ Tom Boy.",
  ],
  [
    "e7c897a336716116",
    "TP.HCM",
    "Dọc hai bờ sông Sài Gòn, chờ màn pháo hoa đêm nay",
    "Tại khu vực đầu hầm sông Sài Gòn, màn pháo hoa dự kiến mở đầu bằng hình cây tre và phối hợp với phần trình diễn trên tháp Saigon Marina IFC.",
  ],
  [
    "5fb604789f973b11",
    "Đà Nẵng",
    "Đón giao thừa từ sông Hàn đến Hội An",
    "Theo lịch Tuổi Trẻ tổng hợp, pháo hoa dự kiến bắt đầu lúc 0 giờ ngày 1/1/2027 tại cầu Nguyễn Văn Trỗi và phường Hội An.",
  ],
  [
    "7e2fc4f0922da900",
    "Hà Nội",
    "Năm điểm ngắm pháo hoa trong 15 phút đầu năm",
    "Kế hoạch đón 2027 ở Hà Nội có hồ Hoàn Kiếm, hồ Tây, khu Mỹ Đình, hồ Văn Quán và một điểm bắn tầm thấp tại Sơn Đồng.",
  ],
];
let edition, key;
let saved = new Set();
let rows = [],
  filtered = [],
  topic = "",
  hour = -1,
  savedOnly = false,
  limit = 15,
  allPicks = false,
  timer;
const fields = [
  "id",
  "title",
  "source",
  "lang",
  "topic",
  "url",
  "published",
  "first_seen",
  "feed",
  "assumed_tz",
];
function notice(message) {
  clearTimeout(timer);
  byId("toast").textContent = message;
  byId("toast").hidden = false;
  timer = setTimeout(() => {
    byId("toast").hidden = true;
  }, 2600);
}
function bookmark(row) {
  return (
    '<button class="save" data-save="' +
    row.id +
    '" aria-pressed="' +
    saved.has(row.id) +
    '" aria-label="Lưu bài ' +
    escapeText(row.title) +
    '">' +
    icon("bookmark") +
    "</button>"
  );
}
function link(row, label) {
  return (
    '<a href="' +
    escapeText(row.url) +
    '" target="_blank" rel="noopener noreferrer">' +
    escapeText(label) +
    icon("external") +
    "</a>"
  );
}
function renderPicks() {
  const legacy = edition.date === "2026-12-31";
  const selections = legacy ? picks : selectHeadlines();
  byId("picks").innerHTML = selections
    .slice(0, allPicks ? selections.length : 3)
    .map(([id, tag, title, body]) => {
      const row = rows.find((r) => r.id === id);
      if (!row) return "";
      return (
        '<article class="pick"><div class="meta"><span class="badge">' +
        escapeText(tag) +
        "</span>" +
        hhmm(row.published) +
        bookmark(row) +
        "</div><h3>" +
        link(row, title) +
        "</h3>" +
        (body ? "<p>" + escapeText(body) + "</p>" : "") +
        '<div class="meta bottom">' +
        link(row, row.source + (row.lang === "en" ? " · EN" : "")) +
        "</div></article>"
      );
    })
    .join("");
  byId("nextPicks").innerHTML = allPicks
    ? "Thu gọn ↑"
    : "Xem thêm " + icon("arrow");
  byId("nextPicks").setAttribute("aria-expanded", String(allPicks));
  byId("nextPicks").hidden = selections.length <= 3;
}
function selectHeadlines() {
  const chosen = [], sources = new Set();
  for (const row of rows) {
    if (!sources.has(row.source)) {
      chosen.push(row);
      sources.add(row.source);
    }
    if (chosen.length === 12) break;
  }
  for (const row of rows) {
    if (chosen.length === 12) break;
    if (!chosen.includes(row)) chosen.push(row);
  }
  return chosen.map((r) => [r.id, r.topic, r.title, ""]);
}
const dateLabel = (date) => date.slice(8, 10) + "/" + date.slice(5, 7) + "/" + date.slice(0, 4);
function updateEdition(meta) {
  const label = dateLabel(edition.date);
  document.title = "Nhịp Sáng · Chuyện đáng đọc ngày " + label;
  document.querySelector('meta[name="description"]').content =
    "Bản lưu tin ngày " + label + " theo giờ Việt Nam (UTC+7). Tìm bài theo nguồn, chủ đề và giờ đăng.";
  byId("editionLabel").textContent = new Intl.DateTimeFormat("vi-VN", {
    weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone: "UTC",
  }).format(new Date(edition.date + "T00:00:00Z"));
  byId("footerEdition").textContent = "Nhịp Sáng · " + label;
  byId("jsonDownload").href = edition.path + "/news.jsonl";
  byId("jsonDownload").download = "nhip-sang-" + edition.date.replaceAll("-", "") + ".jsonl";
  byId("manifestLink").href = edition.path + "/manifest.json";
  const legacy = edition.date === "2026-12-31";
  byId("worldClock").hidden = !legacy;
  byId("heroFigure").hidden = !legacy;
  byId("hero").classList.toggle("metadata-lead", !legacy);
  byId("picksHeading").textContent = legacy ? "Đáng đọc hôm nay" : "Tiêu đề từ các nguồn";
  byId("picksNote").hidden = legacy;
  byId("picksNote").textContent = "Ưu tiên bài mới nhất từ mỗi nguồn, sau đó bổ sung theo giờ đăng. Giữ nguyên tiêu đề RSS; chưa thẩm định độc lập.";
  const lead = legacy ? rows.find((r) => r.id === "3b7f47e033fa92b8") : rows[0];
  if (!legacy) {
    byId("heroKicker").textContent = "Mới nhất trong bản lưu · " + label;
    byId("heroHeading").textContent = lead.title;
    byId("heroBody").textContent = "Tiêu đề do " + lead.source + " cung cấp qua RSS, thuộc mục " + lead.topic + ". Mở bài gốc để đọc nội dung.";
    byId("heroLink").href = lead.url;
    byId("heroSource").textContent = lead.source + " · " + hhmm(lead.published);
  }
  byId("heroSave").innerHTML = lead ? bookmark(lead) : "";
  byId("hero").hidden = false;
}
function listItem(row) {
  return (
    '<article class="story"><time datetime="' +
    escapeText(row.published) +
    '">' +
    hhmm(row.published) +
    '</time><div><h3 lang="' +
    (row.lang === "en" ? "en" : "vi") +
    '">' +
    link(row, row.title) +
    '</h3><div class="meta"><span class="topic">' +
    escapeText(row.topic) +
    "</span> · " +
    escapeText(row.source) +
    (row.lang === "en" ? " · EN" : "") +
    "</div></div>" +
    bookmark(row) +
    "</article>"
  );
}
function counts(key) {
  const map = new Map();
  for (const row of rows) map.set(row[key], (map.get(row[key]) || 0) + 1);
  return [...map.entries()].sort((a, b) => b[1] - a[1]);
}
function render(reset = true) {
  if (reset) limit = 15;
  const words = fold(byId("q").value).split(" ").filter(Boolean);
  const source = byId("source").value,
    lang = byId("lang").value;
  filtered = rows.filter(
    (r) =>
      (!topic || r.topic === topic) &&
      (!source || r.source === source) &&
      (!lang || r.lang === lang) &&
      (!savedOnly || saved.has(r.id)) &&
      (hour < 0 || Number(r.published.slice(11, 13)) === hour) &&
      words.every((w) => r.search.includes(w)),
  );
  if (byId("order").value === "oldest") filtered.reverse();
  const n = filtered.length;
  byId("summary").textContent = [
    n + " bài" + (savedOnly ? " đã lưu" : ""),
    topic,
    source,
    hour === -1 ? "" : pad(hour) + ":00–" + pad(hour) + ":59",
  ]
    .filter(Boolean)
    .join(" · ");
  byId("clear").hidden = !(
    words.length ||
    source ||
    lang ||
    topic ||
    hour !== -1 ||
    savedOnly ||
    byId("order").value === "oldest"
  );
  byId("stories").innerHTML = n
    ? filtered.slice(0, limit).map(listItem).join("")
    : '<p class="empty">' +
      (savedOnly && !saved.size
        ? "Chọn biểu tượng đánh dấu trên một bài để lưu vào trình duyệt này."
        : "Không tìm thấy bài phù hợp. Thử bỏ bớt bộ lọc.") +
      "</p>";
  byId("more").hidden = limit >= n;
  byId("more").textContent =
    "Xem thêm " + Math.min(15, Math.max(0, n - limit)) + " bài ↓";
  byId("share").hidden = savedOnly;
  byId("csv").disabled = !n;
  byId("csv").innerHTML =
    (n === rows.length ? "Tải CSV" : "CSV · " + n + " bài") +
    " " +
    icon("download");
  byId("nSaved").textContent = rows.filter((r) => saved.has(r.id)).length;
  byId("saved").setAttribute("aria-pressed", String(savedOnly));
  for (const el of document.querySelectorAll("[data-topic]"))
    el.setAttribute("aria-pressed", String(el.dataset.topic === topic));
  for (const el of document.querySelectorAll("[data-publisher]"))
    el.setAttribute("aria-pressed", String(el.dataset.publisher === source));
  for (const el of document.querySelectorAll("[data-hour]"))
    el.setAttribute("aria-pressed", String(Number(el.dataset.hour) === hour));
  for (const el of document.querySelectorAll("[data-save]")) {
    el.setAttribute("aria-pressed", String(saved.has(el.dataset.save)));
    el.title = saved.has(el.dataset.save) ? "Bỏ lưu" : "Lưu bài";
  }
}
function resetFilters() {
  byId("lang").value = byId("source").value = byId("q").value = topic = "";
  byId("order").value = "latest";
  hour = -1;
  savedOnly = false;
}
function init(meta) {
  const publishers = counts("source"),
    topics = counts("topic");
  const finished =
    Date.parse(meta.end_exclusive) - Date.parse(meta.start) === 86400000;
  const cutoff =
    meta.end_exclusive.slice(11, 19) +
    (meta.end_exclusive.slice(0, 10) !== meta.start.slice(0, 10)
      ? " ngày " + dateLabel(meta.end_exclusive.slice(0, 10))
      : "");
  byId("period").textContent = "00:00 – " + cutoff + " · Giờ Việt Nam";
  byId("stamp").textContent =
    (finished ? "Khung ngày đã kết thúc · " : "Cập nhật ") +
    hhmm(meta.fetched_at) + " · " + dateLabel(meta.fetched_at.slice(0, 10));
  byId("total").textContent = rows.length;
  byId("stats").textContent =
    rows.length +
    " bài · " +
    publishers.length +
    " nguồn · " +
    topics.length +
    " chủ đề";
  byId("coverage").textContent =
    "Bài đăng từ 00:00 ngày " + dateLabel(edition.date) + " đến trước " +
    cutoff +
    " (UTC+7). Lần đầu thu thập lúc " +
    hhmm(rows.map((r) => r.first_seen).sort()[0]) +
    " ngày " + dateLabel(rows.map((r) => r.first_seen).sort()[0].slice(0, 10)) +
    ", kiểm tra gần nhất lúc " +
    meta.fetched_at.slice(11, 19) + " ngày " + dateLabel(meta.fetched_at.slice(0, 10)) +
    ". Đọc được " +
    meta.feeds.filter((f) => f.status === "ok").length +
    "/" +
    meta.feeds.length +
    " kênh.";
  byId("checks").innerHTML = meta.feeds
    .map(
      (f) =>
        '<div><a target="_blank" rel="noopener noreferrer" href="' +
        escapeText(f.url) +
        '">' +
        escapeText(f.source + " · " + f.topic) +
        "</a> — " +
        (f.status === "ok" ? f.in_window + " mục" : "Chưa đọc được") +
        "</div>",
    )
    .join("");
  byId("topics").innerHTML = [["Tất cả"], ...topics]
    .map(
      ([t], i) =>
        '<button data-topic="' +
        (i ? escapeText(t) : "") +
        '">' +
        escapeText(t) +
        "</button>",
    )
    .join("");
  byId("source").length = 1;
  publishers.forEach(([name]) => byId("source").add(new Option(name, name)));
  byId("publishers").innerHTML = publishers
    .map(
      ([name, n]) =>
        '<button class="sources" data-publisher="' +
        escapeText(name) +
        '">' +
        escapeText(name) +
        "<span>" +
        n +
        "</span></button>",
    )
    .join("");
  const hours = Math.ceil(
    (Date.parse(meta.end_exclusive) - Date.parse(meta.start)) / 3600000,
  );
  const bars = Array(Math.min(24, hours)).fill(0);
  rows.forEach((row) => bars[Number(row.published.slice(11, 13))]++);
  byId("bars").innerHTML = bars
    .map(
      (n, i) =>
        '<button data-hour="' +
        i +
        '" aria-label="' +
        i +
        " giờ, " +
        n +
        ' bài" title="' +
        i +
        " giờ, " +
        n +
        ' bài">' +
        n +
        '<span style="height:' +
        Math.round((n / Math.max(...bars)) * 81) +
        'px"></span>' +
        pad(i) +
        "</button>",
    )
    .join("");
  byId("hourNote").textContent =
    "Giờ Việt Nam · " + rows.length + " bài trong bản lưu";
  updateEdition(meta);
  restoreFilters();
  renderPicks();
  render();
}
function downloadCsv() {
  const cell = (value) => {
    let str = String(value);
    if (/^[\s]*[=+@-]/.test(str)) str = "'" + str;
    return '"' + str.replaceAll('"', '""') + '"';
  };
  const text = [
    fields.join(","),
    ...filtered.map((row) => fields.map((k) => cell(row[k])).join(",")),
  ].join("\r\n");
  const url = URL.createObjectURL(
    new Blob(["\ufeff", text], { type: "text/csv;charset=utf-8" }),
  );
  const a = document.createElement("a");
  a.href = url;
  a.download = "nhip-sang-" + edition.date.replaceAll("-", "") + "-" + filtered.length + ".csv";
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 5000);
}
function toFeed() {
  byId("dong-tin").scrollIntoView({ block: "start" });
}
document.addEventListener("click", (event) => {
  const button = event.target.closest("button");
  if (!button) return;
  const d = button.dataset;
  if (d.clock !== undefined) {
    byId("clock").value = d.clock;
    drawClock();
    return;
  }
  if (d.save) {
    const keep = !saved.has(d.save);
    if (keep) saved.add(d.save);
    else saved.delete(d.save);
    try {
      localStorage.setItem(key, JSON.stringify([...saved]));
      notice(keep ? "Đã lưu trên trình duyệt này" : "Đã bỏ lưu");
    } catch {
      notice("Chỉ lưu tạm trong lần mở trang này");
    }
    render(false);
    return;
  }
  if (d.topic !== undefined) topic = d.topic;
  else if (d.hour !== undefined) {
    hour = hour === Number(d.hour) ? -1 : Number(d.hour);
    toFeed();
  } else if (d.publisher) {
    byId("source").value =
      byId("source").value === d.publisher ? "" : d.publisher;
    toFeed();
  } else if (button.id === "share") {
    shareFilters();
    return;
  } else if (button.id === "clear") resetFilters();
  else if (button.id === "saved") {
    const show = !savedOnly;
    resetFilters();
    savedOnly = show;
    toFeed();
  } else if (button.id === "nextPicks") {
    allPicks = !allPicks;
    renderPicks();
    return;
  } else if (button.id === "more") {
    limit += 15;
    render(false);
    return;
  } else if (button.id === "csv") {
    downloadCsv();
    return;
  } else if (button.id === "retry") {
    load();
    return;
  } else return;
  render();
});
byId("q").addEventListener("input", () => render());
for (const id of ["source", "order", "lang"])
  byId(id).addEventListener("change", () => render());
function restoreFilters() {
  const params = new URLSearchParams(location.search);
  byId("q").value = (params.get("q") || "").slice(0, 250);
  for (const id of ["source", "order", "lang"]) {
    const sel = byId(id);
    if ([...sel.options].some((o) => o.value === params.get(id)))
      sel.value = params.get(id);
  }
  if (rows.some((r) => r.topic === params.get("topic")))
    topic = params.get("topic");
  if (
    params.has("hour") &&
    /^(?:[0-9]|1[0-9]|2[0-3])$/.test(params.get("hour"))
  )
    hour = Number(params.get("hour"));
}
async function shareFilters() {
  const url = new URL(location.pathname, location.origin);
  url.searchParams.set("date", edition.date);
  for (const id of ["q", "source", "lang", "order"]) {
    const val = byId(id).value;
    if (val && val !== "latest") url.searchParams.set(id, val);
  }
  if (topic) url.searchParams.set("topic", topic);
  if (hour >= 0) url.searchParams.set("hour", String(hour));
  url.hash = "dong-tin";
  try {
    await navigator.clipboard.writeText(url.href);
    notice("Đã sao chép liên kết đến danh sách này");
  } catch {
    window.prompt("Sao chép liên kết đến danh sách", url.href);
  }
}
function drawClock() {
  const t = Number(byId("clock").value);
  const format = (diff) =>
    new Date(Date.UTC(2026, 11, 31, 10 + t + diff)).toISOString();
  const label = (s) =>
    s.slice(8, 10) + "/" + s.slice(5, 7) + "/" + s.slice(0, 4);
  byId("places").innerHTML = [
    ["Kiritimati", 14],
    ["Hà Nội", 7],
    ["Hawaii", -10],
    ["Niue", -11],
  ]
    .map(([name, diff]) => {
      const s = format(diff),
        newYear = s.startsWith("2027");
      return (
        '<div class="place ' +
        (newYear ? "newYear" : "") +
        '"><small>' +
        name +
        "</small><strong>" +
        hhmm(s) +
        "</strong>" +
        label(s) +
        "</div>"
      );
    })
    .join("");
  byId("vnClock").textContent = hhmm(format(7)) + " · " + label(format(7));
  byId("clock").setAttribute("aria-valuetext", byId("vnClock").textContent);
}
byId("clock").addEventListener("input", drawClock);
drawClock();
byId("editionDate").addEventListener("change", () => {
  const url = new URL(location.href);
  url.searchParams.set("date", byId("editionDate").value);
  location.assign(url.href);
});
async function chooseEdition() {
  const response = await fetch("editions.json", { cache: "no-cache" });
  if (!response.ok) throw Error("Không tải được danh sách bản tin: HTTP " + response.status);
  const catalog = await response.json();
  const validDate = (value) => typeof value === "string" &&
    /^\d{4}-\d{2}-\d{2}$/.test(value) &&
    Number.isFinite(Date.parse(value + "T00:00:00Z")) &&
    new Date(value + "T00:00:00Z").toISOString().startsWith(value);
  if (!Array.isArray(catalog.editions) || !catalog.editions.length ||
      catalog.editions.some((item) => !validDate(item.date) ||
        item.path !== (item.date === "2026-12-31" ? "data" : "data/" + item.date)) ||
      new Set(catalog.editions.map((item) => item.date)).size !== catalog.editions.length ||
      !catalog.editions.some((item) => item.date === catalog.latest))
    throw Error("Danh sách bản tin không hợp lệ");
  const requested = new URLSearchParams(location.search).get("date") || catalog.latest;
  const select = byId("editionDate");
  select.replaceChildren(...catalog.editions.map((item) => new Option(dateLabel(item.date), item.date)));
  select.disabled = false;
  edition = catalog.editions.find((item) => item.date === requested);
  select.value = edition ? edition.date : "";
  if (!edition) throw Error("Không có bản tin ngày đã chọn");
  key = "nhip-sang:" + edition.date.replaceAll("-", "") + ":saved";
  saved = new Set();
  try {
    const value = JSON.parse(localStorage.getItem(key) || "[]");
    if (Array.isArray(value)) saved = new Set(value.filter((id) => typeof id === "string"));
  } catch {}
}
async function load() {
  try {
    await chooseEdition();
    const [meta, body] = await Promise.all(
      ["manifest.json", "news.jsonl"].map(async (name) => {
        const response = await fetch(edition.path + "/" + name, { cache: "no-cache" });
        if (!response.ok) throw Error("HTTP " + response.status);
        return name.endsWith(".json") ? response.json() : response.text();
      }),
    );
    if (globalThis.crypto?.subtle) {
      const bytes = await crypto.subtle.digest(
        "SHA-256",
        new TextEncoder().encode(body),
      );
      const sum = Array.from(new Uint8Array(bytes), (b) =>
        b.toString(16).padStart(2, "0"),
      ).join("");
      if (sum !== meta.sha256) throw Error("Checksum mismatch");
    }
    const items = body
      .trim()
      .split("\n")
      .map((line) => JSON.parse(line));
    const start = Date.parse(meta.start), end = Date.parse(meta.end_exclusive);
    if (
      meta.start !== edition.date + "T00:00:00+07:00" ||
      !Number.isFinite(start) || !Number.isFinite(end) || end <= start || end - start > 86400000 ||
      !items.length ||
      items.length !== meta.count ||
      new Set(items.map((r) => r.id)).size !== items.length ||
      items.some(
        (r) => !/^https:\/\//.test(r.url) || !/^[0-9a-f]{16}$/.test(r.id) ||
          !r.published.endsWith("+07:00") ||
          !Number.isFinite(Date.parse(r.published)) ||
          Date.parse(r.published) < start || Date.parse(r.published) >= end,
      )
    )
      throw Error("Dữ liệu không đồng bộ");
    rows = items.map((r) => ({
      ...r,
      search: fold([r.title, r.source, r.topic].join(" ")),
    }));
    byId("failure").hidden = true;
    init(meta);
    if (["#du-lieu", "#dong-tin", "#chon-loc"].includes(location.hash))
      byId(location.hash.slice(1)).scrollIntoView();
  } catch (err) {
    byId("failure").hidden = false;
    byId("stamp").textContent = "Lỗi tải dữ liệu";
    console.error(err);
  }
}
load();
