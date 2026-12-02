# GAME HUB · Rust

Arcade offline cho **1–4 người** trên cùng một máy. Chọn số người và thời kỳ trong lobby, mở thẻ game, xem luật rồi vào trận. Có bản desktop Rust, web WebAssembly và Android chơi bằng cảm ứng.

[Chạy desktop](#chạy-từ-source) · [Chạy web](#chạy-web-trên-máy) · [Cấu hình](#cấu-hình) · [Deploy web](#deploy-web) · [Kiểm thử](#kiểm-thử-và-đo-hiệu-năng)

| Game | Thời kỳ trong hub | Số người | Kiểu chơi |
|---|---|---|---|
| Sumo · Võ đài gỗ | Dân gian | 2–4 | Lao tới hoặc trụ vững, đẩy đối thủ ra khỏi vòng đang thu nhỏ. Người cuối còn trong vòng thắng. |
| Xe tăng · Hẻm Đồng | Hiện đại | 2–4 | Đấu xe tăng nhìn từ trên xuống, nấp tường, ghi 5 điểm hoặc dẫn đầu sau 90 giây. |
| Cờ vua | Cổ điển | 1–2 | Đấu máy cơ bản hoặc cùng bàn. Có nhập thành, bắt tốt qua đường và chọn quân phong cấp. |
| Cờ tướng | Dân gian | 1–2 | Xe, pháo, mã, qua sông và cung tướng. Bên hết nước hợp lệ thua. |
| Cờ cá ngựa | Dân gian | 2–4 | Bốn ngựa mỗi màu, đường chung 40 ô, gieo 6 để xuất chuồng và gieo vừa đủ để về đích. |
| Cờ tỉ phú · Phố Hội | Hiện đại | 2–4 | Mua tiệm, nâng cấp hai bậc và thu thuê. Sau 12 lượt mỗi người, so tài sản. |
| Air Hockey | Cổ điển | 2 | Di chuyển tay gạt trong nửa sân, đẩy đĩa qua khe thành. Đội ghi 5 bàn trước thắng. |
| Ur Sprint | Cổ đại | 1–2 | Đua 3 quân, tung hạt, bắt quân và tận dụng ô hoa. Solo đấu máy. |
| Bốc sỏi | Dân gian | 1–4 | Lấy 1–3 viên mỗi lượt. Người lấy viên cuối thắng. Solo đấu máy. |
| Caro | Cổ điển | 1–2 | Nối năm quân, solo đấu máy hoặc thay phiên. |
| 15 Tiles | Cổ điển | 1 | Giải bàn 15 ô xáo bằng các nước hợp lệ. |
| Pong | Cổ điển | 2 | Trả bóng bằng mép vợt, đạt 7 điểm trước. |
| Snake Duel | Cổ điển | 2 | Tranh mồi và sống sót trước đối thủ. |
| Fuse Yard | Hiện đại | 4 | Đặt lõi, đổi trục nổ và kích nổ dây chuyền. |
| Echo Steps | Hiện đại | 1–4 | Nhớ chuỗi hướng qua 5 cấp, thay phiên trên cùng máy. |
| Beacon Rush | Hiện đại | 1–4 | Mỗi người bấm A sau tín hiệu xanh. Tính điểm qua 5 lượt. |
| Neon Hill | Hiện đại | 2–4 | Đứng một mình trong vùng để ghi điểm và tăng tốc khi cần. |

Ur Sprint là biến thể rút gọn do dự án thiết kế, lấy cảm hứng từ bàn cờ Ur của Lưỡng Hà. Nhãn thời kỳ giúp tìm nguồn cảm hứng hoặc phong cách trò chơi. Luật mỗi bản có trong tutorial.

## Bản 0.5

Sumo · Võ đài gỗ hỗ trợ 2, 3 hoặc 4 người trên cùng màn hình. Dùng bốn hướng để di chuyển, nhấn **A** để lao theo hướng đang nhìn, giữ **B** để trụ. Thanh dưới tên người chơi cho biết khi nào có thể lao lần nữa. Võ đài bắt đầu thu nhỏ sau 12 giây. Người trụ được nhận một điểm cho mỗi đối thủ vừa bị loại. Nếu tất cả cùng rơi hoặc còn nhiều người khi hết 45 giây, ván đấu hòa.

## Bản 0.4

Năm trò mới có ảnh bìa và nhạc riêng. Game bàn cờ hỗ trợ chạm quân trực tiếp, bàn phím và tay cầm. Cờ vua sử dụng thư viện Rust [cozy-chess](https://github.com/analog-hors/cozy-chess) để sinh nước hợp lệ. Phong cấp cho phép chọn hậu, xe, tượng hoặc mã. Hub tự hòa khi thế cờ lặp 3 lần hoặc đủ 50 nước mỗi bên không bắt quân và không đi tốt. Cờ tướng dùng luật hòa đơn giản của hub ở lần lặp thế thứ ba hoặc sau 120 lượt liên tiếp không bắt quân / tiến binh. Hai bàn có chế độ đấu máy cơ bản. Cờ cá ngựa dùng đường đua 40 ô và làn nhà riêng. Phố Hội là trò mua bán cửa tiệm do dự án thiết kế, dùng xu trong ván.

## Giao diện và chuyển động

Bộ sưu tập có 17 trò. Mỗi thẻ có ảnh vẽ riêng nhúng trong game. Thẻ nhấc nhẹ khi chọn bằng chuột hoặc tay cầm. Sumo, Air Hockey và Pong nội suy vị trí giữa các tick vật lý. Snake Duel chuyển động giữa các ô trong khi luật va chạm vẫn theo ô. Toàn bộ hiệu ứng hoạt động offline.

## Web và Android

- **Web offline** tải artifact `GAME-HUB-Web-Offline`, giải nén rồi mở `GAME-HUB-Offline.html` trong trình duyệt hiện đại có WebGL. Có thể ngắt mạng trước khi mở. Gói `GAME-HUB-Site` dành cho hosting tĩnh. Gói `GAME-HUB-Web` chứa tài nguyên WASM thô dùng chung với Android.
- **Android** tải `GAME-HUB-Android`, giải nén và cài `app-debug.apk` để thử. Game đã nằm trong app. Nhấn **Vào hub / Play** để mở âm thanh. Trong trận trên màn hình cảm ứng, mỗi vị trí có cụm hướng và nút A/B riêng. Với bốn người, máy tính bảng hoặc tay cầm dễ thao tác hơn điện thoại nhỏ.
- **Phát hành** dùng `app-release.aab` trong cùng artifact. Gói chờ chủ tài khoản ký và nộp qua Play Console. [Build web/Android](https://github.com/trongcheckmateking/game-hub-rust/actions/workflows/web-android.yml) · [Quy trình Google Play](docs/ANDROID-PLAY.md)

## Chơi từ bản build

Mở [GitHub Actions](https://github.com/trongcheckmateking/game-hub-rust/actions/workflows/desktop.yml), chọn lần chạy đã thành công và tải **Artifact** ứng với hệ điều hành. GitHub yêu cầu đăng nhập để tải artifact. Giải nén gói tải về.

| Nền tảng | Mở game |
|---|---|
| Windows | Chạy `GAME-HUB.exe`. |
| macOS | Giải nén `GAME-HUB-macOS.zip` rồi mở `GAME HUB.app`. Gói dùng chữ ký ad-hoc, chưa notarize. Gói Universal chạy trên cả Intel và Apple Silicon. |
| Linux x86_64 | `chmod +x GAME-HUB-x86_64.AppImage` rồi chạy `./GAME-HUB-x86_64.AppImage`. Nếu hệ thống thiếu FUSE, dùng `./GAME-HUB-x86_64.AppImage --appimage-extract-and-run`. |

Tất cả hình, font và nhạc được nhúng vào chương trình. Sau khi tải, có thể ngắt mạng để chơi. Artifact `GAME-HUB-gameplay` chứa clip quay giao diện và âm thanh trực tiếp từ bản Linux. Linux cần môi trường desktop có OpenGL, âm thanh ALSA và quyền truy cập thiết bị tay cầm.

## Chạy từ source

Cài Rust stable và Cargo bằng [rustup](https://rustup.rs/). Windows dùng toolchain MSVC với Visual Studio C++ Build Tools. macOS dùng Xcode Command Line Tools. Trên Ubuntu/Debian, cài các thư viện sau trước khi build.

```sh
sudo apt-get install build-essential pkg-config libasound2-dev libudev-dev libgl1-mesa-dev libx11-dev libxi-dev libxcursor-dev
```

```sh
git clone https://github.com/trongcheckmateking/game-hub-rust.git
cd game-hub-rust
cargo run
cargo test --locked --all-targets
cargo build --release --locked
```

Lần build đầu tải crates về máy. Sau khi đã tải đủ dependency, có thể dùng `cargo run --offline`. Bản release trong `target/release/`. Các bước đóng gói native nằm trong [workflow desktop](.github/workflows/desktop.yml) và `packaging/`.

Xem [roadmap các trò gốc](docs/ROADMAP.md) để đối chiếu bản đã có và các mục tiếp theo.

## Chạy web trên máy

Từ thư mục gốc của repo, dùng Rust stable và Python 3.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown --bin game-hub
python3 scripts/package-web.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist/site
```

Windows có thể thay `python3` bằng `py -3`. Mở `http://127.0.0.1:8000/`, chọn **Vào hub / Play**. Máy chủ này chỉ phục vụ file trong khi thử bản web. Để chơi ngay cả khi mở lần đầu ngoại tuyến, mở trực tiếp `dist/GAME-HUB-Offline.html`.

## Cấu hình

Âm lượng nhạc, hiệu ứng, VI/EN, kiểu chữ và phím từng người nằm ở **Cài đặt**. M và F11 điều khiển âm thanh và toàn màn hình. Kỷ lục tách theo game và số người. Thư mục `data/` có JSON mẫu. Xem [Save và backup](#save-và-backup) để tìm dữ liệu thật. Game chạy cục bộ, quá trình cấu hình và deploy không cần API key, tài khoản người chơi hoặc database.

## Deploy web

| Đích | Nội dung |
|---|---|
| Hosting tĩnh | Đưa **nội dung** `dist/site/` lên HTTPS. Giữ các đường dẫn tương đối để trang chạy ở cả domain gốc lẫn `/game-hub-rust/`. Phục vụ `.wasm` với MIME `application/wasm` và `.bin` với `application/octet-stream`. |
| GitHub Pages | Trong **Settings → Pages → Build and deployment → Source**, chọn **GitHub Actions**. Vào **Actions → Web and Android offline → Run workflow**, chọn nhánh `main`, bật **Publish web to GitHub Pages** rồi chạy. Job `pages` trả về URL khi deploy thành công. Push thường chỉ build và test. |
| Android | Gradle đọc `dist/web/`. Thư mục này chứa runtime và WASM thô, đủ để chơi trên WebView khi máy không có mạng. |

Trình duyệt hỗ trợ giải nén dùng `game-hub.gzip.bin`; trình duyệt cũ hoặc lần tải gói nén thất bại sẽ dùng `game-hub.wasm`. Hosting nên phục vụ file `.bin` như dữ liệu nhị phân thông thường. Sau khi vào hub, chuyển game, chơi và lưu điểm đều thực hiện trên thiết bị. Muốn mở lại từ đầu trong chế độ máy bay, dùng bản HTML offline hoặc app Android.

## Kiểm thử và đo hiệu năng

```sh
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --bin game-hub -- -D warnings
cargo run --release --locked --example measure_xiangqi
```

Bộ test Rust kiểm tra input, va chạm, save, khôi phục giao dịch và vòng đời game. Cùng một chuỗi thao tác được phát lại cho hai ván ở mỗi số người được hỗ trợ để đối chiếu điểm, kết quả và sự kiện âm thanh. Cờ tướng còn so toàn bộ nước hợp lệ với chương trình tham chiếu đi từng ô. Benchmark đo khởi tạo ván cờ tướng 2P trên CPU, gồm tạo bàn và sinh nước đi đầu tiên.

Sau khi build web, cài Playwright Core vào thư mục tạm hoặc chạy trong CI. Ví dụ trên Linux/macOS có Chrome:

```sh
npm install --prefix /tmp/hub-test playwright-core@1.56.1 --no-audit --no-fund
export NODE_PATH=/tmp/hub-test/node_modules
export CHROME_BIN=/usr/bin/google-chrome
node scripts/smoke-web.cjs
node scripts/smoke-web.cjs mobile
node scripts/test-hosted.cjs
```

Đặt `CHROME_BIN` theo vị trí Chrome/Chromium trên máy. Hai lượt HTML offline mở đủ 17 trò, đếm các yêu cầu HTTP và lưu ảnh vào `target/`. Test hosting tự mở máy chủ loopback dưới đường dẫn con, kiểm tra tải nén và dự phòng, ngắt mạng, chơi hết một ván ba người, đối chiếu kỷ lục và chơi lại. CI còn đóng gói desktop và chạy Android trên máy ảo.

### Kiểm tra bảo mật

Chạy `cargo install --locked cargo-audit --version 0.23.0` rồi `cargo audit` để đối chiếu `Cargo.lock` với RustSec. Workflow cũng thực hiện kiểm tra này. Ngày 01/12/2026 có hai cảnh báo cần theo dõi. Macroquad có cảnh báo về an toàn bộ nhớ và chưa có phiên bản vá theo RustSec. Trình đọc font `ttf-parser` đã ngừng bảo trì. Game sử dụng các font đóng gói sẵn trong repo. [Macroquad / RUSTSEC-2025-0035](https://rustsec.org/advisories/RUSTSEC-2025-0035.html) · [ttf-parser / RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)

## Bàn phím và tay cầm

| Vị trí | Lên / xuống / trái / phải | Hành động A | Hành động B |
|---|---|---|---|
| P1 | W / S / A / D | F hoặc Space | G |
| P2 · trận 2P | ↑ / ↓ / ← / → | Enter, Num 0 hoặc K | Shift phải hoặc L |
| P2 · trận 3–4P | ↑ / ↓ / ← / → | Enter hoặc Num 0 | Shift phải |
| P3 | I / K / J / L | U | O |
| P4 | Num 8 / 5 / 4 / 6 | Num 7 | Num 9 |

Trong **Cài đặt → Phím điều khiển**, chọn P1–P4, chọn hành động rồi nhấn phím mới. Một phím mới thay thế các phím phụ cho hành động đó. Hub kiểm tra trùng phím ở mọi số người. Máy thiếu numpad có thể đổi phím P4, hoặc sử dụng tay cầm. Một số bàn phím bỏ sót tổ hợp nhiều phím nhấn đồng thời, nên thử trước một trận bốn người.

Tay cầm Xbox/PS dùng D-pad hoặc cần trái để di chuyển. A/× là hành động A, B/○ là hành động B. Thiết bị được gán vào slot trống thấp nhất, thứ tự kết nối xác định P1 → P4. Bàn phím vẫn điều khiển slot tương ứng. Trong menu có thể dùng D-pad và A/×. Nút Start tạm dừng hoặc tiếp tục.

| Phím chung | Tác dụng |
|---|---|
| Esc | Tạm dừng / tiếp tục trận, quay lại từ hướng dẫn |
| R | Chơi lại trận hiện tại |
| Backspace | Về hub từ trận đấu |
| M / F11 | Mute toàn bộ / bật tắt toàn màn hình |
| ↑ ↓ hoặc Tab, Enter | Chọn mục rồi kích hoạt |

## Kiến trúc

```text
game-hub-rust/
├── Cargo.toml
├── src/
│   ├── main.rs                  Cửa sổ native
│   ├── lib.rs                   API cho ứng dụng và integration tests
│   ├── core/
│   │   ├── game.rs              MiniGame, kết quả, va chạm
│   │   ├── clock.rs             Mô phỏng 60 tick/giây
│   │   ├── input.rs             Slot, bàn phím, gilrs, remap
│   │   ├── scene.rs             Trạng thái launcher
│   │   ├── audio.rs             Mixer nhạc và hiệu ứng
│   │   └── save.rs              JSON, backup, ghi nguyên tử
│   ├── games/
│   │   ├── mod.rs               Registry, metadata, factory
│   │   ├── table.rs             Hàm vẽ dùng chung cho nhóm trò bàn cờ
│   │   └── <game>/mod.rs        Các module game trong bảng danh mục phía trên
│   └── ui/                      Lobby, widgets, cài đặt, vòng lặp scene
├── assets/                      Ảnh, font, WAV nhúng sẵn
├── data/                        Ví dụ dữ liệu ở trạng thái ban đầu
├── tests/                       Test core và vòng đời game
├── docs/ROADMAP.md              Kế hoạch đủ 36 trò
├── packaging/                   Đóng gói native
├── web/                         Trang chơi, lớp điều khiển cảm ứng và chính sách riêng tư
├── android/                     App Android, kiểm thử trên máy ảo, kiểm tra quyền
├── scripts/                     Đóng gói web, quay demo và thử trình duyệt offline
└── .github/workflows/           Build và kiểm thử desktop, web, Android
```

```mermaid
flowchart TD
    I["Bàn phím và tay cầm"] --> S["Input theo P1–P4"]
    S --> H["Hub và scene manager"]
    H --> R["Registry mini-game"]
    R --> G["MiniGame đang chơi"]
    G --> A["Audio"]
    G --> H
    H --> J["Settings và kỷ lục JSON"]
```

Rust + Macroquad dùng cùng một codebase native cho ba hệ điều hành. `gilrs` xử lý thiết bị, `serde_json` lưu dữ liệu. Mỗi frame hiển thị lấy input một lần, giữ cạnh nhấn đến tick, chạy logic với `dt = 1/60` rồi render. FPS hiển thị thực tế tùy máy. Mỗi game có thể chạy test logic mà không mở cửa sổ.

## Thêm game và tìm lỗi

1. Tạo `src/games/<ten>/mod.rs` và một struct implement `MiniGame`. Dùng `Config.seed` cho ngẫu nhiên để tái hiện lỗi.
2. Viết luật trong `handle_input` và `update`, vẽ ở `render`. Kết thúc bằng `ResultState::Winner(slot)` hoặc `Draw`. Slot nội bộ bắt đầu từ 0.
3. Thêm `pub mod` và một `Entry` vào `CATALOG` ở `games/mod.rs`, gồm các số người hỗ trợ (ví dụ `&[2, 3, 4]`), tag, độ khó, thumbnail, BGM riêng, hai bản hướng dẫn và factory. Hub tự hiển thị chế độ và phân trang khi danh mục vượt quá ba thẻ.
4. Thêm test cạnh module cho luật đặc thù. Chạy `cargo test`, sau đó kiểm tra **Hub → Hướng dẫn → Chơi → Pause → Chơi lại → Kết quả**.
5. Commit mỗi mốc bằng mẫu `[Trong] - Mô tả thay đổi`. Khi báo lỗi, ghi tên game, số người, thiết bị, các bước tái hiện và commit đang thử.

## Save và backup

Game ghi `settings.json` và `highscores.json` vào thư mục dữ liệu của tài khoản hệ điều hành. Đường dẫn cụ thể hiện ở **Cài đặt → Dữ liệu trên máy**. Mỗi kỷ lục được lưu theo cặp game và số người, ví dụ `snake:2`. **Xuất backup** ghi `gamehub-backup.json` vào đường dẫn hiển thị. Sao chép file này đến cùng vị trí trên máy mới và chọn **Nhập backup**. Xóa dữ liệu yêu cầu xác nhận, bản backup đã xuất vẫn dùng được. Font DejaVu đi kèm [giấy phép](assets/fonts/LICENSE.txt).

Trên web/Android, game dùng bộ nhớ riêng của origin. Xuất/nhập trong game lưu và phục hồi một bản chụp cục bộ trên cùng trình duyệt/ứng dụng. Xóa dữ liệu trình duyệt hoặc gỡ app có thể xóa cả bản này.
