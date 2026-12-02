pub mod air_hockey;
pub mod beacon;
pub mod caro;
pub mod chess;
mod duel;
pub mod echo;
pub mod fuse_yard;
pub mod hill;
pub mod horses;
pub mod market;
pub mod pong;
pub mod snake;
pub mod stones;
pub mod sumo;
mod table;
pub mod tank;
pub mod tiles;
pub mod ur;
pub mod xiangqi;
use macroquad::prelude::{draw_text_ex, Color, TextParams};
fn caption(s: &str, x: f32, y: f32, size: f32, c: Color) {
    // Scoreboards and board labels share glyphs even when panels resize the text.
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font_size: 32,
            font_scale: size / 32.,
            color: c,
            ..Default::default()
        },
    );
}

pub fn color(slot: usize) -> Color {
    Color::from_hex([0xadf56e, 0x79bdff, 0xff927e, 0xffdb74][slot])
}
use crate::core::game::{Config, MiniGame};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Era {
    Ancient,
    Traditional,
    Classic,
    Modern,
}
impl Era {
    pub const ALL: [Self; 4] = [
        Self::Ancient,
        Self::Traditional,
        Self::Classic,
        Self::Modern,
    ];
    pub fn label(self, en: bool) -> &'static str {
        match (self, en) {
            (Self::Ancient, false) => "Cổ đại",
            (Self::Traditional, false) => "Dân gian",
            (Self::Classic, false) => "Cổ điển",
            (Self::Modern, false) => "Hiện đại",
            (Self::Ancient, true) => "Ancient",
            (Self::Traditional, true) => "Traditional",
            (Self::Classic, true) => "Classic",
            (Self::Modern, true) => "Modern",
        }
    }
}
pub struct Entry {
    pub id: &'static str,
    pub title: &'static str,
    pub modes: &'static [usize],
    pub era: Era,
    pub difficulty: u8,
    pub art: &'static [u8],
    pub music: &'static [u8],
    pub rules: [&'static [&'static str]; 2],
    factory: fn() -> Box<dyn MiniGame>,
}
impl Entry {
    pub fn start(&self, players: usize, seed: u64) -> Box<dyn MiniGame> {
        assert!(self.modes.contains(&players));
        let mut g = (self.factory)();
        g.init(players, Config { seed });
        g
    }
}
pub const CATALOG: &[Entry] = &[
    Entry {
        id: "pong",
        title: pong::TITLE,
        modes: &[2],
        era: Era::Classic,
        difficulty: 1,
        art: include_bytes!("../../assets/art/pong.png"),
        music: include_bytes!("../../assets/audio/pong.wav"),
        rules: [
            &[
                "Lên / xuống để di chuyển vợt.",
                "Đánh bằng mép vợt để đổi góc bóng.",
                "Đưa bóng qua vạch cuối sân. Ai đạt 7 điểm trước sẽ thắng.",
            ],
            &[
                "Move your paddle up or down.",
                "Strike near the tip to change the angle.",
                "Pass the far baseline to score. First to 7 wins.",
            ],
        ],
        factory: || Box::new(pong::Pong::default()),
    },
    Entry {
        id: "snake",
        title: snake::TITLE,
        modes: &[2],
        era: Era::Classic,
        difficulty: 2,
        art: include_bytes!("../../assets/art/snake.png"),
        music: include_bytes!("../../assets/audio/snake.wav"),
        rules: [
            &[
                "Rẽ bằng bốn hướng. Rắn luôn tiến và không thể quay đầu ngay.",
                "Ăn mồi +2. Đụng tường hoặc thân rắn sẽ bị loại.",
                "Sống sót +5 và thắng. Cùng bị loại thì hòa. Hết 90 giây xét điểm.",
            ],
            &[
                "Steer in four directions. No instant reversal.",
                "Fruit gives 2 points. Walls or bodies eliminate you.",
                "Sole survivor wins (+5). Double crash draws. At 90s highest score wins.",
            ],
        ],
        factory: || Box::new(snake::Snake::default()),
    },
    Entry {
        id: "fuse-yard",
        title: fuse_yard::TITLE,
        modes: &[4],
        era: Era::Modern,
        difficulty: 2,
        art: include_bytes!("../../assets/art/fuse-yard.png"),
        music: include_bytes!("../../assets/audio/fuse-yard.wav"),
        rules: [
            &[
                "A đặt lõi. B đổi trục ngang / dọc cho lõi tiếp theo.",
                "Sau 1,6 giây, xung đi 3 ô mỗi phía, phá kiện (+1) và kích lõi khác.",
                "Người cuối cùng thắng (+5). Hết 100 giây xét điểm người còn sống.",
            ],
            &[
                "A drops a core. B switches its horizontal / vertical axis.",
                "After 1.6s the pulse travels 3 tiles, breaks crates (+1) and chains cores.",
                "Last survivor wins (+5). At 100s compare surviving scores.",
            ],
        ],
        factory: || Box::new(fuse_yard::FuseYard::default()),
    },
    Entry{ id:"ur",title:"Ur Sprint",modes:&[1, 2],era:Era::Ancient,difficulty:2,art:include_bytes!("../../assets/art/ur.png"),music:include_bytes!("../../assets/audio/ur.wav"),rules:[&["A gieo bốn hạt nhị phân. Dùng hướng để chọn quân hợp lệ, A để đi.","Chặng 5–12 dùng chung. Bắt quân đối phương, trừ ô hoa 8. Ô hoa cho thêm lượt.","Đưa đủ 3 quân về ô 15 bằng đúng số bước để thắng. 1P đấu máy."],&["A rolls four binary dice. Use directions to select a legal runner; A moves.","Spaces 5–12 are shared. Capture rivals except on rosette 8. Rosettes grant another turn.","Bring three runners exactly to 15. Solo plays against the CPU."]],factory:||Box::new(ur::Ur::default()) },
    Entry{ id:"caro",title:"Caro",modes:&[1, 2],era:Era::Classic,difficulty:2,art:include_bytes!("../../assets/art/caro.png"),music:include_bytes!("../../assets/audio/caro.wav"),rules:[&["Dùng bốn hướng để chọn giao điểm. A đặt quân.","Năm quân liên tiếp ngang, dọc hoặc chéo sẽ thắng. Bàn đầy thì hòa.","Chơi một mình đấu máy hoặc hai người thay phiên."],&["Move the cursor with directions. A places a stone.","Make five or more in a row horizontally, vertically or diagonally. A full board draws.","Play solo against the CPU or alternate between two seats."]],factory:||Box::new(caro::Caro::default()) },
    Entry{ id:"stones",title:"Bốc sỏi",modes:&[1, 2, 3, 4],era:Era::Traditional,difficulty:1,art:include_bytes!("../../assets/art/stones.png"),music:include_bytes!("../../assets/audio/stones.wav"),rules:[&["Khởi đầu với 21 viên sỏi. Mỗi lượt lấy 1, 2 hoặc 3 viên.","Trái/phải đổi số lượng, A xác nhận. Lượt chuyển theo thứ tự P1 → P2…","Người lấy viên cuối thắng. 1P thi với máy."],&["Start with 21 stones. Take 1, 2 or 3 on your turn.","Left/right changes the count; A confirms. Seats take turns in order.","Take the final stone to win. Solo plays against the CPU."]],factory:||Box::new(stones::Stones::default()) },
    Entry{ id:"tiles",title:"15 Tiles",modes:&[1],era:Era::Classic,difficulty:2,art:include_bytes!("../../assets/art/tiles.png"),music:include_bytes!("../../assets/audio/tiles.wav"),rules:[&["Di chuyển ô trống bằng bốn phím hướng.","Xếp các số từ 1 tới 15 theo hàng ngang. Ô trống ở góc dưới bên phải.","Mọi bàn đều xáo từ trạng thái đích. Ít lượt hơn được nhiều điểm hơn."],&["Move the empty square with the four directions.","Arrange 1 through 15 in reading order with the gap at bottom right.","Every shuffle is solvable. Fewer moves earn a higher score."]],factory:||Box::new(tiles::Tiles::default()) },
    Entry{ id:"echo",title:"Echo Steps",modes:&[1, 2, 3, 4],era:Era::Modern,difficulty:2,art:include_bytes!("../../assets/art/echo.png"),music:include_bytes!("../../assets/audio/echo.wav"),rules:[&["Xem các mũi tên sáng lần lượt, rồi bấm lại đúng thứ tự.","Mỗi bước đúng +1. Sai thì đến lượt tiếp theo.","Qua 5 cấp, ai nhớ đúng nhiều nhất thắng. Có thể chuyền máy."],&["Watch the arrows light up, then repeat the sequence.","Each correct direction scores 1. A mistake ends your turn.","Highest score over five levels wins. Pass the device between seats."]],factory:||Box::new(echo::Echo::default()) },
    Entry{ id:"beacon",title:"Beacon Rush",modes:&[1, 2, 3, 4],era:Era::Modern,difficulty:1,art:include_bytes!("../../assets/art/beacon.png"),music:include_bytes!("../../assets/audio/beacon.wav"),rules:[&["Mỗi người dùng nút A riêng. Chờ đèn chuyển từ đỏ sang xanh rồi bấm.","Bấm sớm hoặc quá 1,2 giây được 0 ở lượt đó.","Thi 5 lượt. Phản xạ nhanh được nhiều điểm hơn."],&["Each seat uses its own A. Wait for the light to turn green, then tap.","A false start or a reaction later than 1.2 seconds scores zero for that heat.","Five heats. Faster valid reactions earn more points."]],factory:||Box::new(beacon::Beacon::default()) },
    Entry{ id:"hill",title:"Neon Hill",modes:&[2, 3, 4],era:Era::Modern,difficulty:2,art:include_bytes!("../../assets/art/hill.png"),music:include_bytes!("../../assets/audio/hill.wav"),rules:[&["Dùng bốn hướng để chạy, A để tăng tốc ngắn.","Đứng một mình trong vòng được 1 điểm mỗi nửa giây. Có tranh chấp thì dừng tính.","Vòng đổi chỗ mỗi 6 giây. Sau 36 giây, người nhiều điểm nhất thắng."],&["Move in four directions; A gives a short sprint.","Occupy the circle alone for 1 point per half-second. Contested time earns nothing.","The hill moves every six seconds. Highest score at 36 seconds wins."]],factory:||Box::new(hill::Hill::default()) },
    Entry {
        id: "air-hockey",
        title: "Air Hockey",
        modes: &[2],
        era: Era::Classic,
        difficulty: 1,
        art: include_bytes!("../../assets/art/air-hockey.png"),
        music: include_bytes!("../../assets/audio/air-hockey.wav"),
        rules: [
            &["Di chuyển tay gạt bằng bốn hướng trong nửa sân của mình.",
              "Đón đĩa rồi đẩy về khe thành đối thủ. Tay gạt đang di chuyển đánh mạnh hơn.",
              "Ghi 5 bàn trước để thắng."],
            &["Move your striker in four directions inside your half.",
              "Strike the puck into the goal opening. A moving striker adds speed.",
              "First to five goals wins."],
        ],
        factory: || Box::new(air_hockey::AirHockey::default()),
    },
    Entry {
        id: "tank", title: "Xe tăng · Hẻm Đồng", modes: &[2, 3, 4], era: Era::Modern, difficulty: 1,
        art: include_bytes!("../../assets/art/tank.png"),
        music: include_bytes!("../../assets/audio/tank.wav"),
        rules: [&["Bốn hướng để lái và ngắm. Giữ A để bắn, giữ B để khóa hướng nòng.", "Tường chặn xe và đạn. Trúng đối thủ được 1 điểm. Xe hồi sinh có khiên ngắn.", "Đạt 5 điểm hoặc dẫn đầu khi hết 90 giây để thắng. Đồng điểm thì hòa."], &["Steer and aim with directions. Hold A to fire, B to strafe with aim locked.", "Cover blocks both cars and shots. A hit scores 1. Respawning grants a brief shield.", "First to 5 or the leader at 90 seconds wins. Tied leaders draw."]],
        factory: || Box::new(tank::Tanks::default()),
    },
    Entry {
        id: "chess", title: "Cờ vua", modes: &[1, 2], era: Era::Classic, difficulty: 2,
        art: include_bytes!("../../assets/art/chess.png"),
        music: include_bytes!("../../assets/audio/chess.wav"),
        rules: [&["Trắng đi trước. Chạm quân rồi chạm ô đích, hoặc dùng hướng và A. B để hủy.", "Chiếu hết để thắng. Có nhập thành, bắt tốt qua đường, và chọn một trong bốn quân phong cấp.", "1P đấu máy cơ bản. Hub tự hòa khi lặp thế 3 lần, 50 nước mỗi bên không bắt/đi tốt, hoặc hết nước không bị chiếu."], &["White moves first. Tap a piece then a target, or use directions and A. B cancels.", "Checkmate wins. Castling, en passant and four promotion choices are supported.", "Solo has a beginner CPU. Threefold repetition, 50 quiet move pairs, and stalemate draw automatically."]],
        factory: || Box::new(chess::Chess::default()),
    },
    Entry {
        id: "xiangqi", title: "Cờ tướng", modes: &[1, 2], era: Era::Traditional, difficulty: 2,
        art: include_bytes!("../../assets/art/xiangqi.png"),
        music: include_bytes!("../../assets/audio/xiangqi.wav"),
        rules: [&["Đỏ đi trước. Chạm quân và giao điểm, hoặc dùng hướng và A. B để hủy.", "Mã bị cản chân, pháo ăn qua một ngòi. Tượng ở bên sông nhà, hai tướng không được đối mặt.", "Bên hết nước đi thua. 1P đấu máy cơ bản. Luật hub: hòa sau 3 lần lặp thế hoặc 120 lượt không bắt / tiến binh."], &["Red moves first. Tap a piece and destination or use directions and A. B cancels.", "Horse legs can be blocked. Cannons capture over one screen. Generals cannot face.", "No legal move loses. Solo has a beginner CPU. House draw at 3 repeats or 120 plies without a capture / forward soldier move."]],
        factory: || Box::new(xiangqi::Xiangqi::default()),
    },
    Entry {
        id: "horses", title: "Cờ cá ngựa", modes: &[2, 3, 4], era: Era::Traditional, difficulty: 1,
        art: include_bytes!("../../assets/art/horses.png"),
        music: include_bytes!("../../assets/audio/horses.wav"),
        rules: [&["A để gieo. Gieo 6 được xuất chuồng hoặc đi, rồi thêm lượt. Chọn ngựa bằng hướng và A hoặc chạm.", "Đi đủ số bước, không vượt quân chắn. Đáp lên ngựa đối thủ để đá về chuồng.", "Bản đường đua 40 ô: vào làn nhà, gieo vừa đủ để về đích. Đưa đủ 4 ngựa về trước để thắng."], &["A rolls. A six can launch or move a horse and gives another turn. Select with directions and A or tap.", "Move the full roll without passing a horse. Landing on an opponent sends it back.", "This 40-space course has private home lanes and an exact finish. Bring all four horses home first."]],
        factory: || Box::new(horses::Horses::default()),
    },
    Entry {
        id: "market", title: "Cờ tỉ phú · Phố Hội", modes: &[2, 3, 4], era: Era::Modern, difficulty: 2,
        art: include_bytes!("../../assets/art/market.png"),
        music: include_bytes!("../../assets/audio/market.wav"),
        rules: [&["A hoặc chạm để gieo. A mua cửa tiệm chưa có chủ hoặc nâng cấp tiệm của mình, B bỏ qua.", "Qua Bến nhận 45 xu. Ghé tiệm đối thủ trả thuê. Hội chợ cho xu, ô phí thu 35 xu.", "Thiếu tiền trả thì phá sản. Người cuối còn lại thắng, hoặc so tiền và giá trị tiệm sau 12 lượt mỗi người."], &["A or tap to roll. A buys an available shop or upgrades your own. B passes.", "Passing the port pays 45. Pay rent at rival shops, earn at fairs, pay 35 on fee spaces.", "Unable to pay means bankruptcy. Last solvent player wins, or compare cash and property after 12 turns each."]],
        factory: || Box::new(market::Market::default()),
    },
    Entry {
        id: "sumo", title: "Sumo · Võ đài gỗ", modes: &[2, 3, 4], era: Era::Traditional, difficulty: 1,
        art: include_bytes!("../../assets/art/sumo.png"),
        music: include_bytes!("../../assets/audio/sumo.wav"),
        rules: [&["Dùng bốn hướng để di chuyển. A lao theo hướng đang nhìn, giữ B để trụ vững.",
                  "Tâm võ sĩ vượt mép vòng thì bị loại. Vòng thu nhỏ từ giây 12. Người trụ cuối thắng.",
                  "Còn trụ được +1 cho mỗi đối thủ vừa rơi. Cùng rơi hết hoặc còn nhiều người sau 45 giây thì hòa."],
                &["Steer with the four directions. A dashes in the facing direction. Hold B to brace.",
                  "Your center must stay inside the ring. It shrinks after 12 seconds. Last one standing wins.",
                  "Survivors get +1 per rival out. A simultaneous final exit or multiple survivors at 45s is a draw."]],
        factory: || Box::new(sumo::Sumo::default()),
    },
];
