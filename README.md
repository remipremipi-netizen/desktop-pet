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
- **Lịch nhắc tự đặt giờ** (ăn trưa, giải lao, tan làm...): sửa file `%LOCALAPPDATA%\DesktopPet\lich-nhac.txt` từ menu khay > Lịch nhắc > Sửa lịch nhắc. Mỗi dòng `11:30 T2-T6 Đến giờ ăn trưa rồi!`; lưu là app tự cập nhật
- **Lái ô tô**: ngồi ô tô mui trần chạy qua lại, nhả khói, bấm còi "Bíp bíp!"
- **Cho ăn & độ vui**: chỉ số no bụng / vui (rê chuột lên con vật để xem); chuột phải > Cho ăn (bánh mì, cá, kem, cơm). Đói thì kêu, buồn thì rơi nước mắt và đi chậm
- **Chơi bóng**: quả bóng bãi biển nảy trên màn hình, các con đuổi theo và đá; kéo/ném bóng được bằng chuột
- **Thời tiết & mùa**: thỉnh thoảng mưa (che ô), tháng 12 có tuyết (đội mũ len, nặn người tuyết), Tết giơ lì xì và bắn pháo hoa, chúc Giáng sinh / năm mới
- **Báo pin & mạng**: pin còn 20% / 10% thì nhắc cắm sạc, cắm sạc thì vui; mất mạng thì buồn, có mạng lại thì nhảy cẫng lên
- **Học tiếng Anh**: chuột phải con vật (hoặc icon khay) > Học tiếng Anh
  - *Học một từ mới*: con vật giơ thẻ từ trong bong bóng (từ, phiên âm, loại từ = nghĩa + câu ví dụ)
  - *Đố vui*: con vật hỏi nghĩa của từ, bạn chọn 1 trong 4 đáp án ngay trong menu; đúng thì nó thả tim, sai thì nó nói lại đáp án
  - *Tự dạy / ôn từ* mỗi 1/2/3/5/10/15/30/60 phút (mặc định 5): xen kẽ một từ mới và một câu ôn bài (hỏi trước, 10 giây sau tự nói đáp án); tạm nghỉ khi đang chạy phiên làm việc Pomodoro
  - Từ được chọn **ngẫu nhiên đều** trong cả danh sách (ưu tiên từ chưa học bao giờ), **không lặp lại từ đã học trong ngày**; mỗi từ chỉ bị đố một lần mỗi ngày
  - *Từ đã học hôm nay*: xem 30 từ mới nhất ngay trong menu (bấm vào để con vật nhắc lại), hoặc mở cả danh sách trong Notepad; sang ngày mới danh sách tự xoá
  - Nhớ tiến độ: trả lời đúng 3 lần liên tiếp là thuộc
  - Có sẵn **3000 từ thông dụng nhất** (gần 3.500 mục kể cả cụm từ), mỗi từ có nghĩa, phiên âm, loại từ và một câu ví dụ. Tự thêm/sửa trong `%LOCALAPPDATA%\DesktopPet\tu-vung.txt` (Học tiếng Anh > Sửa danh sách từ). Mỗi dòng `goal | mục tiêu | My goal is to learn 5 words a day. | /goul/ (n.)` (câu ví dụ và phiên âm không bắt buộc)
  - Khi app có danh sách mặc định mới, file cũ được cất thành `tu-vung-cu.txt`
- **Đổi màu**: 7 màu (cam, xanh dương, xanh lá, hồng, tím, vàng, xám), cho tất cả hoặc mỗi con một màu; đổi riêng từng con bằng chuột phải
- Icon khay hệ thống, khởi động cùng Windows (HKCU), tự ẩn khi có game/video toàn màn hình

## Điều khiển

| Thao tác | Kết quả |
|---|---|
| Kéo chuột trái | Nhấc lên; vung rồi thả để ném |
| Bấm nhẹ | Nhảy và thả tim |
| Chuột phải | Menu hành động |
| Thả file vào | Ăn |
| Icon khay | Thêm con, ẩn/hiện, Pomodoro, nhắc nghỉ, học tiếng Anh, bong bóng chat, màu, kích thước, tự khởi động, thoát |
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
- `src/ball.rs` — quả bóng (cửa sổ layered, vật lý nảy, kéo/ném)
- `src/schedule.rs` — đọc file lịch nhắc (có unit test)
- `src/english.rs` — học tiếng Anh: danh sách từ, tiến độ, câu đố (có unit test)
- `src/tu-vung.txt` — danh sách 3000 từ mặc định (nhúng vào exe)
- `src/net.rs` — kiểm tra có Internet (Network List Manager)
- `src/sys.rs` — màn hình, cửa sổ, CPU/RAM, registry HKCU
- `src/audio.rs` — đo âm lượng loa để nhảy theo nhạc
