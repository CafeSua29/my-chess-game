# Nguồn hình quân cờ và kho ván

Đọc file này khi: thêm hay đổi một hình trong `app/art/`, làm lại kho ván trong `data/games/`, hoặc đóng gói, phát hành game (phải giữ lời ghi công).

Hình quân cờ vua và hình của các quân tùy biến lấy từ bộ hình mở [game-icons.net](https://game-icons.net), giấy phép [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/): được dùng và sửa, kể cả trong sản phẩm bán, **với điều kiện ghi tên tác giả**. Game ghi công ở cuối trang Thư viện quân (`strings.libraryCredits`) và ở file này; bỏ một trong hai chỗ là vi phạm giấy phép.

Đây là một thư viện hình dùng chung, không phải tài nguyên của một game cờ nào: luật "không dùng tài nguyên của game khác" (`docs/progress.md`, mục "Quyết định") vẫn giữ nguyên.

## Đã sửa gì

Mọi hình đều được đổi màu theo bên (trắng, đen, đỏ, xanh…) và thêm viền bằng CSS; `npm run gen:art` co hình vào khung của quân. Bốn file trong `app/art/` khác bản gốc, ghi ở cột cuối của bảng. `heads/giraffe.svg` là hình tự vẽ của Fog Chess.

## Thêm hình mới

1. Lấy hình từ game-icons.net (hoặc tự vẽ), giữ một `<path>` trong khung 512×512, lưu thành `app/art/heads/<khóa icon>.svg`.
2. Thêm một dòng vào bảng dưới: tên hình gốc và tác giả ghi trên trang của hình đó.
3. Chạy `npm run gen:art`. Tác giả chưa có tên trong `strings.libraryCredits` vẫn được ghi công qua cụm "các tác giả khác" và bảng này.

Hình từ nguồn khác phải có giấy phép cho dùng trong sản phẩm bán và cho sửa; ghi nguồn, tác giả, giấy phép vào đây.

## Bảng nguồn

Tên hình gốc là tên trên game-icons.net (`https://game-icons.net/1x1/<tác giả>/<tên>.html`). Hình có hai tác giả: bộ hình có hai hình cùng tên của hai người, ghi cả hai.

| File trong `app/art/` | Hình gốc | Tác giả | Đã sửa |
|---|---|---|---|
| `chess/king.svg` | `chess-king` | Skoll |  |
| `chess/queen.svg` | `chess-queen` | Skoll |  |
| `chess/rook.svg` | `chess-rook` | Skoll |  |
| `chess/bishop.svg` | `chess-bishop` | Skoll |  |
| `chess/knight.svg` | `chess-knight` | Skoll | lật ngang |
| `chess/pawn.svg` | `chess-pawn` | Skoll |  |
| `heads/tower.svg` | `stone-tower` | Lorc |  |
| `heads/mitre.svg` | `chess-bishop` | Skoll | bỏ đế |
| `heads/mitre_cross.svg` | `pope-crown` | Delapouite |  |
| `heads/crown.svg` | `crown` | Lorc |  |
| `heads/coronet.svg` | `jewel-crown` | Delapouite |  |
| `heads/turban.svg` | `turban` | Delapouite |  |
| `heads/helmet.svg` | `visored-helm` | Lorc |  |
| `heads/helmet_plume.svg` | `crested-helmet` | Lorc |  |
| `heads/horned_helm.svg` | `viking-helmet` | Delapouite |  |
| `heads/winged_helm.svg` | `elf-helmet` | Kier Heyl |  |
| `heads/cap.svg` | `robin-hood-hat` | Delapouite |  |
| `heads/horse.svg` | `horse-head` | Delapouite, Lorc |  |
| `heads/horse_moon.svg` | `chess-knight` | Skoll | bỏ đế, lật ngang, khoét thêm hình |
| `heads/zebra.svg` | `chess-knight` | Skoll | bỏ đế, lật ngang, khoét thêm hình |
| `heads/unicorn.svg` | `unicorn` | Delapouite |  |
| `heads/pegasus.svg` | `pegasus` | Skoll |  |
| `heads/centaur.svg` | `centaur` | Delapouite |  |
| `heads/camel.svg` | `camel-head` | Delapouite |  |
| `heads/giraffe.svg` | không có | Fog Chess | tự vẽ |
| `heads/antlers.svg` | `deer-head` | Caro Asercion |  |
| `heads/elephant.svg` | `elephant` | Delapouite |  |
| `heads/mammoth.svg` | `mammoth` | Delapouite |  |
| `heads/bull.svg` | `buffalo-head` | Delapouite |  |
| `heads/bison.svg` | `bison` | Delapouite |  |
| `heads/minotaur.svg` | `minotaur` | Lorc |  |
| `heads/ram.svg` | `ram-profile` | Delapouite |  |
| `heads/rhino.svg` | `rhinoceros-horn` | Delapouite |  |
| `heads/bear.svg` | `bear-head` | Delapouite |  |
| `heads/lion.svg` | `lion` | Lorc |  |
| `heads/sphinx.svg` | `greek-sphinx` | Delapouite |  |
| `heads/cat.svg` | `lynx-head` | Delapouite |  |
| `heads/tiger.svg` | `tiger-head` | Delapouite |  |
| `heads/wolf.svg` | `wolf-head` | Lorc |  |
| `heads/bird.svg` | `eagle-head` | Delapouite |  |
| `heads/owl.svg` | `owl` | Lorc |  |
| `heads/raven.svg` | `raven` | Lorc |  |
| `heads/flamingo.svg` | `flamingo` | Delapouite |  |
| `heads/heron.svg` | `heron` | Caro Asercion |  |
| `heads/duck.svg` | `duck` | Delapouite |  |
| `heads/firebird.svg` | `hawk-emblem` | Lorc |  |
| `heads/griffon.svg` | `griffin-symbol` | Delapouite |  |
| `heads/dragon.svg` | `dragon-head` | Faithtoken, Lorc |  |
| `heads/drake.svg` | `spiked-dragon-head` | Delapouite |  |
| `heads/wyvern.svg` | `wyvern` | Lorc |  |
| `heads/grasshopper.svg` | `cricket` | Delapouite |  |
| `heads/kangaroo.svg` | `kangaroo` | Delapouite |  |
| `heads/frog.svg` | `frog` | Lorc |  |
| `heads/crab.svg` | `crab` | Lorc |  |
| `heads/scorpion.svg` | `scorpion` | Lorc |  |
| `heads/wasp.svg` | `bee` | Lorc |  |
| `heads/squirrel.svg` | `squirrel` | Delapouite |  |
| `heads/snake.svg` | `snake` | Lorc |  |
| `heads/cobra.svg` | `cobra` | Delapouite, Skoll |  |
| `heads/lizard.svg` | `gecko` | Lorc |  |
| `heads/chameleon.svg` | `chameleon-glyph` | DarkZaitzev |  |
| `heads/medusa.svg` | `medusa-head` | Cathelineau |  |
| `heads/hydra.svg` | `hydra` | Lorc |  |
| `heads/kraken.svg` | `giant-squid` | Delapouite |  |
| `heads/mermaid.svg` | `mermaid` | Delapouite |  |
| `heads/ghost.svg` | `ghost` | Lorc |  |
| `heads/spectre.svg` | `spectre` | Lorc |  |
| `heads/skull.svg` | `death-skull` | Sbed |  |
| `heads/vampire.svg` | `vampire-dracula` | Delapouite |  |
| `heads/bat.svg` | `evil-bat` | Lorc |  |
| `heads/troll.svg` | `troll` | Skoll |  |
| `heads/cyclops.svg` | `cyclops` | Lorc |  |
| `heads/golem.svg` | `golem-head` | Delapouite |  |
| `heads/totem.svg` | `totem` | Delapouite |  |
| `heads/scarecrow.svg` | `scarecrow` | Lorc |  |
| `heads/flame.svg` | `flame` | Carl Olsen |  |
| `heads/torch.svg` | `torch` | Delapouite |  |
| `heads/bomb.svg` | `unlit-bomb` | Lorc |  |
| `heads/cannon.svg` | `cannon` | Lorc |  |
| `heads/siege.svg` | `catapult` | HeavenlyDog |  |
| `heads/trebuchet.svg` | `trebuchet` | Delapouite |  |
| `heads/siege_tower.svg` | `siege-tower` | Delapouite |  |
| `heads/bow.svg` | `high-shot` | Lorc |  |
| `heads/musket.svg` | `blunderbuss` | Lorc |  |
| `heads/crosshair.svg` | `crosshair` | Delapouite |  |
| `heads/harpoon.svg` | `harpoon-trident` | Lorc |  |
| `heads/spear.svg` | `stone-spear` | Lorc |  |
| `heads/halberd.svg` | `sharp-halberd` | Delapouite |  |
| `heads/axe.svg` | `battle-axe` | Lorc |  |
| `heads/swords.svg` | `crossed-swords` | Lorc |  |
| `heads/club.svg` | `wood-club` | Delapouite |  |
| `heads/hammer.svg` | `thor-hammer` | Delapouite |  |
| `heads/vise.svg` | `clamp` | Delapouite |  |
| `heads/strongman.svg` | `muscle-up` | Lorc |  |
| `heads/shield.svg` | `checked-shield` | Lorc |  |
| `heads/flag.svg` | `flying-flag` | Lorc |  |
| `heads/banner.svg` | `knight-banner` | Delapouite |  |
| `heads/drum.svg` | `drum` | Delapouite |  |
| `heads/eye.svg` | `bolt-eye` | Lorc |  |
| `heads/spyglass.svg` | `spyglass` | Lorc |  |
| `heads/gem.svg` | `cut-diamond` | Lorc |  |
| `heads/star.svg` | `polar-star` | Delapouite |  |
| `heads/comet.svg` | `comet-spark` | Lorc |  |
| `heads/swirl.svg` | `vortex` | Lorc |  |
| `heads/tornado.svg` | `whirlwind` | Lorc |  |
| `heads/blink.svg` | `teleport` | Lorc |  |
| `heads/djinn.svg` | `djinn` | Delapouite |  |
| `heads/wizard.svg` | `wizard-face` | Delapouite |  |
| `heads/witch.svg` | `witch-face` | Cathelineau |  |
| `heads/hood.svg` | `hood` | Lorc |  |
| `heads/ninja.svg` | `ninja-head` | DarkZaitzev |  |
| `heads/mask.svg` | `duality-mask` | Lorc |  |
| `heads/jester.svg` | `jester-hat` | Delapouite |  |
| `heads/charm.svg` | `charm` | Lorc |  |
| `heads/pilgrim.svg` | `pilgrim-hat` | Delapouite |  |
| `heads/pirate.svg` | `pirate-captain` | Delapouite |  |
| `heads/plague.svg` | `plague-doctor-profile` | Delapouite |  |
| `heads/lantern.svg` | `old-lantern` | Delapouite |  |
| `heads/cage.svg` | `cage` | Delapouite |  |
| `heads/book.svg` | `open-book` | Lorc |  |
| `heads/halo.svg` | `angel-outfit` | Lorc |  |
| `heads/leaf.svg` | `oak-leaf` | Delapouite |  |
| `heads/snowflake.svg` | `snowflake-1` | Lorc |  |
| `heads/egg.svg` | `dinosaur-egg` | Lorc |  |
| `heads/wall.svg` | `brick-wall` | Delapouite |  |
| `heads/shell.svg` | `nautilus-shell` | Faithtoken |  |
| `heads/stupa.svg` | `pagoda` | Delapouite |  |

## Kho ván

Các ván cờ tướng trong `data/games/xiangqi/` (roadmap 61) là ván đấu thật của các giải, làm từ bộ `xqdb` của dự án mở [wukong-xiangqi](https://github.com/maksimKorzh/wukong-xiangqi) (Maksym Korzh, giấy phép MIT), vốn là các trang của kho ván Liên đoàn Cờ tướng Thế giới (wxf.ca). Giấy phép MIT cho chép, sửa và phát hành lại, kể cả trong sản phẩm bán, **với điều kiện giữ lời ghi bản quyền và bản giấy phép**: file `data/games/xiangqi/LICENSE.txt` đi theo dữ liệu vào mọi gói, và tab "Kho ván" ghi nguồn dưới danh sách (`strings.shelfSources`). Bỏ một trong hai chỗ là vi phạm giấy phép.

Đã sửa gì so với nguồn: tên kỳ thủ viết một kiểu, tên Hán-Việt cho kỳ thủ Trung Quốc và dấu tiếng Việt cho kỳ thủ Việt Nam, tên giải viết tiếng Việt, bỏ ván dưới 20 nước và ván trùng, nước đi viết lại theo cách ghi Việt Nam (`scripts/games-library.mjs`).

**Bảng tên tiếng Việt** (`scripts/lib/xiangqi-names.json`, roadmap 66) do Claude làm, không chép từ bảng nào có sẵn. Tên kỳ thủ viết bằng chữ Hán lấy từ các danh sách công khai (bảng đẳng cấp phân của Hiệp hội Cờ tướng Trung Quốc 2011–2023, tên file của các bộ kỳ phổ mở, Wikipedia tiếng Trung, và chính các tên chữ Hán trong `xqdb`): tên người là sự kiện, không ai giữ bản quyền. Âm Hán-Việt của từng chữ tra từ bảng [hanviet-pinyin-wordlist](https://github.com/ph0ngp/hanviet-pinyin-wordlist) (Phong Phan, giấy phép MIT) và bảng Unihan của Unicode (pinyin, chữ giản thể); hai bảng đó chỉ dùng lúc làm, không nằm trong repo hay trong gói. Tên giải do Claude dịch tay. Tên nào sai thì sửa thẳng trong file JSON rồi chạy lại script.

Các ván cờ vua trong `data/games/standard/` (roadmap 66) làm từ [bộ ván phát sóng của Lichess](https://database.lichess.org/#broadcasts), các file theo tháng từ 01/2020 tới 12/2026. Lichess phát hành bộ này theo **CC0 1.0** (phạm vi công cộng): chép, sửa, phát hành lại, kể cả trong sản phẩm bán, không cần xin phép hay ghi nguồn. Game vẫn ghi nguồn (`data/games/standard/LICENSE.txt`, dòng dưới danh sách) để người chơi biết ván từ đâu ra. Đã sửa gì so với nguồn: chỉ lấy ván mà cả hai kỳ thủ có Elo từ 2500 tới dưới 3000; bỏ ván của engine, ván bullet, ván của tài khoản không có tên, ván dưới 20 nước, ván trùng; mỗi kỳ thủ viết một kiểu; bỏ ghi chú, giờ, biến phụ; cắt hai nước Vua báo kết quả ở cuối.

Không có gì trong kho lấy từ app Kỳ Viện hay app cờ nào khác. Thêm ván từ nguồn khác thì nguồn đó phải cho phát hành lại; ghi nguồn, tác giả, giấy phép vào đây và đặt bản giấy phép cạnh dữ liệu.
