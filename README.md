# Desktop Pet

Những con pixel màu cam sống trên màn hình Windows. Viết bằng Rust + Win32, không cần quyền admin.

## Tính năng

- Đi, nhảy, nhảy dù, bay tên lửa, ngủ, vẫy tay, quét nhà, hắt hơi
- Leo tường, đi lộn ngược trên mép màn hình
- Nhảy lên đứng trên thanh tiêu đề cửa sổ; kéo cửa sổ thì nó đi theo
- Trốn sau taskbar, đuổi theo con trỏ chuột
- Nhiều con cùng lúc: chào nhau, đuổi bắt nhau; đẻ con nhỏ đi theo bố mẹ
- Kéo file thả vào để nó "ăn" (chỉ là hoạt ảnh, file không bị đụng tới)
- Nhảy múa khi máy phát âm thanh
- Câu cá, đọc sách, uống cà phê
- Ban đêm đội mũ ngủ; đúng giờ chẵn giơ biển báo giờ
- Đổ mồ hôi khi CPU/RAM quá tải
- **Đi biển**: nhảy dù, buông dù lao xuống biển, bơi, lên bờ xây lâu đài cát rồi ngồi ghế dưới ô, đeo kính râm uống nước dừa
- **Bong bóng chat**: thỉnh thoảng nói chuyện bằng tiếng Việt (chào buổi sáng, đói bụng, bị ném thì kêu chóng mặt...); tắt được ở khay
- **Nhắc nghỉ ngơi**: mỗi 20/30/45/60 phút giơ biển nhắc uống nước, nghỉ mắt, vươn vai
- **Pomodoro**: 25 phút làm / 5 phút nghỉ (nghỉ dài 15 phút sau mỗi 4 phiên); giơ biển + thông báo Windows khi hết giờ, thời gian còn lại hiện khi rê chuột lên icon khay
- **Đổi màu**: 7 màu (cam, xanh dương, xanh lá, hồng, tím, vàng, xám), cho tất cả hoặc mỗi con một màu; đổi riêng từng con bằng chuột phải
- Icon khay hệ thống, khởi động cùng Windows (HKCU), tự ẩn khi có game/video toàn màn hình

## Điều khiển

| Thao tác | Kết quả |
|---|---|
| Kéo chuột trái | Nhấc lên; vung rồi thả để ném |
| Bấm nhẹ | Nhảy và thả tim |
| Chuột phải | Menu hành động |
| Thả file vào | Ăn |
| Icon khay | Thêm con, ẩn/hiện, Pomodoro, nhắc nghỉ, bong bóng chat, màu, kích thước, tự khởi động, thoát |
| Chạy exe lần nữa | Thêm một con |

## Build

```powershell
cargo build --release
```

Kiểm tra sprite: `target\release\desktop-pet.exe --snapshot poses.bmp` vẽ mọi tư thế ra một ảnh.

## Cài đặt (không cần admin)

Chép `target\release\desktop-pet.exe` cùng các file trong `installer\` vào một thư mục rồi chạy `install.cmd`.
App được cài vào `%LOCALAPPDATA%\Programs\DesktopPet`, kèm shortcut trong Start Menu. Gỡ bằng `uninstall.cmd`.

## Cấu trúc

- `src/main.rs` — app, icon khay, menu, tương tác giữa các con
- `src/pet.rs` — trạng thái, vật lý, hành vi của một con
- `src/draw.rs` — sprite pixel và phụ kiện
- `src/bubble.rs` — bong bóng chat (cửa sổ layered, chữ vẽ bằng GDI)
- `src/sys.rs` — màn hình, cửa sổ, CPU/RAM, registry HKCU
- `src/audio.rs` — đo âm lượng loa để nhảy theo nhạc
