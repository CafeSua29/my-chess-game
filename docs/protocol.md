# Giao thức host ↔ giao diện

Giao thức là hợp đồng giữa `chess-host` (Rust) và app (TypeScript). Type ở hai phía sinh từ cùng một nguồn: các struct Rust trong `crates/host/src/protocol.rs` và `chess-core`, xuất sang `app/src/shared/protocol/` bằng ts-rs.

## Truyền tải

- Mỗi dòng một JSON. Client gửi `RequestEnvelope { id: u32, req, peer?: u32 }`, host trả `ResponseEnvelope { id, res, peer? }` với cùng `id` và cùng `peer`.
- Host xử lý tuần tự, mỗi request đúng một response. Sau response, host có thể ghi thêm vài dòng **sự kiện** `EventEnvelope { event, peer? }` (không có `id`): báo cho người chơi kia những gì vừa đổi (mục "Sự kiện" của [protocol-messages.md](protocol-messages.md)).
- `peer` chỉ có trong phòng online: số của khách mà dòng đó đến từ hoặc đi tới. Giao diện của máy này không bao giờ đặt `peer`; chỉ process main của Electron đặt nó lên dòng của khách, nên khách không giả được người khác (mục "Chơi online" của [protocol-online.md](protocol-online.md)). Dòng ra không có `peer` là cho giao diện của máy này.
- Log ghi ra **stderr**; stdout chỉ dành cho JSON.
- Client đánh `id` từ 1. `id = 0` dành riêng cho dòng hỏng.
- Dòng không đọc được thì host trả `Error` với `id` lấy được từ dòng đó, hoặc 0 nếu không lấy được. Host không thoát và không panic.
- Khi stdin đóng (EOF), host thoát với code 0. Nhờ vậy host không sống sót khi Electron chết.
- Dòng trống bị bỏ qua.

## Ví dụ

```
→ {"id":1,"req":{"type":"Hello"}}
← {"id":1,"res":{"type":"Hello","protocol":19,"version":"0.1.0"}}

→ {"id":2,"req":{"type":"NewGame","variant":"fog","human":"White","bot":"alphabeta","seed":42,"level":2,"clock":{"initial_ms":180000,"increment_ms":2000}}}
← {"id":2,"res":{"type":"Game","info":{"id":"fog","name":"Fog of War","width":8,"height":8,"players":2,"geometry":"square","frames":[…],"fog":true,"win":"capture_royal","max_hidden":0,"pieces":[…],"tiles":[{"id":"plain",…}],"portals":[],"zones":[],"events":[]},"game":{"view":{…,"out":[]},"moves":[],"clock":{"control":{…},"left_ms":[180000,180000]},"players":[{"color":"White","name":"","you":true,"connected":true},{"color":"Black","name":"alphabeta","bot":"alphabeta","level":2,"you":false,"connected":true}]}}}

→ {"id":3,"req":{"type":"MakeMove","mv":{"from":{"file":4,"rank":1},"to":{"file":4,"rank":3}}}}
← {"id":3,"res":{"type":"View","game":{"view":{"variant":"fog","perspective":"White",…,"my_last_landing":{"file":4,"rank":3}},"moves":[{"color":"White","notation":"e4","piece":"pawn"},{"color":"Black"}],"clock":{…,"running":"White"},…}}}

→ {"id":4,"req":{"type":"MakeMove","mv":{"from":{"file":1,"rank":0},"to":{"file":1,"rank":0},"action":"ambush"}}}
← {"id":4,"res":{"type":"View","game":{…}}}      (chỉ ở biến thể có mai phục; ô b1 trong view có "hidden":true, danh sách nước ghi "(Nb1)")

Phòng online, nhìn từ stdin/stdout của host chủ phòng (main đặt `peer`):
→ {"id":5,"req":{"type":"OpenRoom","variant":"fog","color":"White","name":"An"}}
← {"id":5,"res":{"type":"Room","room":{"variant":{…},"color":"White","people":[{"color":"White","name":"An","you":true,"connected":true,"rematch":false}],"free":1,"playing":false}}}
→ {"id":1,"req":{"type":"JoinRoom","name":"Bình"},"peer":1}
← {"id":1,"res":{"type":"Joined","token":"…","room":{…,"color":"Black"},"info":{…},"game":{…}},"peer":1}
← {"event":{"type":"Game","info":{…},"game":{…}}}
← {"event":{"type":"Room","room":{…,"people":[{"color":"White","name":"An",…},{"color":"Black","name":"Bình","you":false,"connected":true,"rematch":false}],"free":0,"playing":true}}}
→ {"id":6,"req":{"type":"MakeMove","mv":{…e2e4…}}}
← {"id":6,"res":{"type":"View","game":{…}}}
← {"event":{"type":"View","game":{…}},"peer":1}     (view của Đen: không có e4 trong sương, moves[0] không có notation)

→ this is not json
← {"id":0,"res":{"type":"Error","message":"bad request: expected ident at line 1 column 2"}}
```

## Chạy host

```
chess-host [--data <dir>] [--fsf <file>] [--pikafish <file>]… [--stockfish <file>]… [--saves <dir>]
chess-host --install-pikafish <bản phát hành .7z> --into <dir> [--for <win32|linux|darwin|android>]
chess-host --install-stockfish <bản phát hành .zip hoặc .tar.gz> --into <dir> [--for <win32|linux|darwin|android>]
```

Thứ tự tìm thư mục dữ liệu: tham số `--data`; nếu không có thì biến môi trường `CHESS_DATA_DIR`; nếu vẫn không có thì đi ngược từ thư mục hiện tại, rồi từ thư mục chứa file exe, lên trên để tìm thư mục `data/` có `variants/`.

`--fsf`: binary Fairy-Stockfish cho bot `fsf`. Không có thì host thử biến môi trường `FOG_CHESS_FSF`, rồi `engines/fairy-stockfish/` ở thư mục exe, thư mục hiện tại và các thư mục cha của chúng. Không tìm thấy, hoặc binary không chạy được, thì `ListBrains` không có `fsf`; host vẫn chạy bình thường. Xem [rules/fsf.md](rules/fsf.md).

`--pikafish` (v40, nhận nhiều lần): những chỗ có thể có Pikafish. Host tìm lại ở đó mỗi lần cần, nên cài trong lúc app đang mở vẫn dùng được ngay. `--install-pikafish` không chạy giao thức: nó giải nén bản đã tải rồi thoát. Xem [rules/pikafish.md](rules/pikafish.md).

`--stockfish` (27/12/2026, nhận nhiều lần) và `--install-stockfish`: như trên, cho Stockfish chính thức (bot `stockfish`, chỉ cờ vua). Không đổi type nào của giao thức, nên `PROTOCOL_VERSION` giữ nguyên: host cũ chỉ không có bot đó. Xem [rules/stockfish.md](rules/stockfish.md).

`--for` (27/12/2026): lấy chương trình của hệ điều hành khác, để `npm run dist` đưa engine vào gói của hệ điều hành đích. Khi đó chương trình không được chạy thử (máy này không chạy được nó). Thiếu `--for` thì là hệ điều hành đang chạy, có chạy thử. Tên lạ, hay hệ điều hành không có bản phát hành nào được ghi, thì báo lỗi.

`--saves`: thư mục lưu ván. App truyền `<userData>/saves` (biến môi trường `FOG_CHESS_SAVES_DIR` thay được, dùng cho e2e). Không có thì host vẫn chạy, chỉ các request lưu ván trả `Error`. Định dạng file: [rules/match.md](rules/match.md), mục "Lưu ván".

Nếu dữ liệu không nạp được, host **vẫn chạy**: `Hello` và `ListBrains` trả lời bình thường, còn `ListVariants` và `NewGame` trả `Error` kèm lý do, để giao diện hiện được nguyên nhân.

Thử bằng tay: `npm run host:smoke` (build rồi chạy `scripts/host-smoke.mjs`). Không dùng `echo … | chess-host`, vì cách quote khác nhau giữa các shell. Script nhận `--bin <file>` và `--data <dir>` để thử binary đã đóng gói.

## Khi sửa giao thức

1. Sửa type Rust.
2. Chạy `npm run gen:types`, rồi sửa code TypeScript cho khớp. `npm run check` fail nếu quên bước này.
3. Thay đổi không tương thích thì tăng `PROTOCOL_VERSION` ở **cả hai phía cùng lúc**: `crates/host/src/protocol.rs` và `app/src/shared/protocol-version.ts`. ts-rs không xuất hằng số, nên hằng phía TS viết tay, đặt ngoài thư mục sinh tự động (thư mục đó bị xóa mỗi lần gen).
4. Cập nhật tài liệu này.
5. Thêm bất cứ thứ gì vào `PlayerView` hay `Response` đều phải kèm test chứng minh không rò rỉ thông tin trong sương hay về quân đang mai phục.
6. Sửa hằng `PROTOCOL_VERSION` trong `scripts/host-smoke.mjs`. `crates/host/tests/host.rs` dùng chính hằng của Rust nên không phải sửa.

Lưu ý với ts-rs: field `Option` có `skip_serializing_if` phải kèm `#[cfg_attr(feature = "ts", ts(optional))]`. Thiếu thì TS ra `T | null`, không khớp với JSON (field bị bỏ hẳn).
