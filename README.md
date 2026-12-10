# Desktop Cat – Mèo cưng trên màn hình

Những chú mèo pixel đáng yêu sống trên màn hình Windows. Viết bằng Rust + Win32, không cần quyền admin.
Có thể chạy cùng lúc với Desktop Pet.

![Xem trước](xem-truoc-meo.png)

![Tính năng v1.3](xem-truoc-v1.3.png)

## 10 kiểu lông mèo ngoài đời

Mèo cam, mèo mướp, mèo xám tro (Anh lông ngắn), mèo mun (đen, mắt vàng), mèo trắng,
mèo tam thể, mèo Xiêm (mắt xanh, mặt/tai/chân/đuôi sẫm), mèo bò sữa, mèo vàng kem, mèo xám vằn.
Chọn cho tất cả (khay > Kiểu lông) hoặc từng con (chuột phải > Lông con này), hoặc mỗi con một kiểu ngẫu nhiên.

## Hành động của mèo

- **Săn mồi**: thỉnh thoảng có **chuột** chạy dưới đất, **bướm** bay lượn, **ruồi** vo ve (hoặc thả từ menu).
  Mèo đuổi theo, cúi rạp người, ngoáy mông rồi vồ; chuột thấy mèo thì chạy trốn. Bắt được thì khoe chiến lợi phẩm
- **Bắt cá trong bể**: ngồi rình bể cá vàng, khều nước bắn tung tóe, bắt được thì ăn luôn
- **Ngủ cuộn tròn**: cuộn thành cục, đuôi quấn quanh, bụng phập phồng, bay chữ Z
- **Vuốt ve**: rê chuột lên mèo thì nó nhắm mắt kêu "Rừ rừ~", thả tim, nói mức no bụng / độ vui.
  Vuốt qua lại nhiều thì mèo **nằm ngửa phơi bụng** (đôi khi "bụng là cái bẫy"!).
  Để con trỏ yên cạnh đầu thì mèo **cọ đầu** vào. **Chọc (bấm) liên tục** thì mèo **xù lông khè**, rồi **quay lưng dỗi**;
  vuốt ve hoặc cho ăn để làm lành
- **Ngồi lên cửa sổ đang dùng**: mèo nhảy lên thanh tiêu đề cửa sổ bạn đang làm việc,
  thỉnh thoảng nằm vạ che bớt chữ để đòi chơi (bấm vào nó là nó vui). Tắt ở icon khay
- **Nằm khoanh chân** (kiểu ổ bánh mì), thích nhất là nằm trên **thanh tiêu đề cửa sổ**
- **Hất cốc**: đang ngồi trên cửa sổ thì đi ra mép, khều khều cái cốc rồi hất rơi. "Không phải tớ đâu nha!"
- **Liếm lông**, **cào móng** vào cột cào, **chui vào hộp các-tông** (thỉnh thoảng thụt xuống rồi ló mắt nhìn)
- **Cuộn len**: cuộn len lăn nảy trên màn hình, mèo đuổi theo vờn; kéo/ném được bằng chuột
- **Cho ăn**: cá, pate, sữa, hạt. Đói thì kêu "Meooo!", buồn thì đi chậm
- **Mèo con & nhiều mèo**: mèo con chạy theo mẹ; mèo mẹ **liếm lông** cho con, cả nhà **ngủ chung**;
  các con mèo **cụng mũi**, **vật nhau đùa**, chào nhau, đuổi bắt
- **Nhiệm vụ & cấp độ**: mỗi ngày 3 nhiệm vụ (cho ăn, vuốt ve, bắt chuột...). Chăm mèo được XP, lên cấp
  mở khoá **phụ kiện**: vòng cổ, chuông vàng, nơ hồng, kính râm, vương miện (chuột phải > Phụ kiện)
- Leo tường, đi lộn ngược trên mép màn hình, trốn sau taskbar, nhảy dù, hắt xì, nhảy theo nhạc
- Bong bóng chat tiếng Việt kiểu mèo gọi "sen"; ban đêm đội mũ ngủ; giờ chẵn giơ biển báo giờ

## Tiện ích giữ lại

- **Lịch nhắc tự đặt giờ**: khay > Lịch nhắc > Sửa lịch nhắc, mở `%LOCALAPPDATA%\DesktopCat\lich-nhac.txt`.
  Mỗi dòng `11:30 T2-T6 Đến giờ ăn trưa rồi!`. Giờ ghi kiểu 24h **hoặc AM/PM** (`2:30 PM`, `9:00 AM`, `2:30 CH`)
- **Nhắc nghỉ ngơi** mỗi 20/30/45/60 phút, **Pomodoro** 25/5
- **Thời tiết & mùa**: mưa (che ô), tuyết (mũ len), Tết lì xì, pháo hoa
- **Báo pin yếu / mất mạng**
- Icon khay hệ thống, khởi động cùng Windows (HKCU), tự ẩn khi có game/video toàn màn hình

## Điều khiển

| Thao tác | Kết quả |
|---|---|
| Kéo chuột trái | Nhấc lên; vung rồi thả để ném |
| Bấm nhẹ | Nhảy, kêu meo, thả tim (bấm liên tục 5 lần: mèo giận dỗi) |
| Rê chuột lên mèo | Vuốt ve: kêu rừ rừ; vuốt nhiều thì nằm ngửa |
| Để con trỏ yên cạnh đầu mèo | Mèo cọ đầu vào |
| Chuột phải | Menu hành động |
| Thả file vào | Ăn (chỉ là hoạt ảnh, file không bị đụng tới) |
| Icon khay | Thêm mèo, ẩn/hiện, Pomodoro, nhắc nghỉ, lịch nhắc, thời tiết, kiểu lông, kích thước, tự khởi động, thoát |
| Chạy exe lần nữa | Thêm một con |

## Build

```powershell
cargo build --release
```

Kiểm tra sprite: `target\release\desktop-cat.exe --snapshot poses.bmp` vẽ mọi tư thế ra một ảnh.

## Cài đặt (không cần admin)

Chép `target\release\desktop-cat.exe` cùng các file trong `installer\` vào một thư mục rồi chạy `install.cmd`.
App được cài vào `%LOCALAPPDATA%\Programs\DesktopCat`, kèm shortcut trong Start Menu. Gỡ bằng `uninstall.cmd`.

## Cấu trúc

- `src/main.rs` — app, icon khay, menu, tương tác giữa các con
- `src/pet.rs` — trạng thái, vật lý, hành vi của một con mèo
- `src/draw.rs` — sprite mèo, bộ lông (sọc, tam thể, Xiêm, bò sữa) và phụ kiện
- `src/bubble.rs` — bong bóng chat (cửa sổ layered, chữ vẽ bằng GDI)
- `src/ball.rs` — cuộn len (cửa sổ layered, vật lý nảy, kéo/ném)
- `src/prey.rs` — chuột, bướm, ruồi cho mèo săn (cửa sổ xuyên chuột)
- `src/stats.rs` — thống kê, cấp độ, nhiệm vụ hằng ngày, phụ kiện
- `src/schedule.rs` — đọc file lịch nhắc, hiểu cả AM/PM (có unit test)
- `src/net.rs` — kiểm tra có Internet (Network List Manager)
- `src/sys.rs` — màn hình, cửa sổ, CPU/RAM, pin, registry HKCU
- `src/audio.rs` — đo âm lượng loa để nhảy theo nhạc
