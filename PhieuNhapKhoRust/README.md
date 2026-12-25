# Ứng dụng Phiếu yêu cầu nhập kho (Rust)

## Chạy ngay trên Windows

- Biên dịch bản mới bằng `./build.ps1 build --release`, rồi tạo ZIP để cài trên máy khác bằng `./package.ps1`. Các EXE cũ trong `dist/` không tự cập nhật khi biên dịch.
- Mặc định mẫu phiếu là `Thamkhao.xlsx` (bản chuyển đổi từ `Thamkhao.xls`), nằm cạnh EXE trong gói cài đặt; ứng dụng cũng có bản mẫu nhúng làm dự phòng.
- Nếu không tìm thấy file bên cạnh EXE, ứng dụng dùng bản trong `template/` hoặc bản nhúng làm dự phòng. File `Thamkhao.xls` gốc được giữ nguyên.

## Giao diện một màn hình

Màn hình ban đầu có ba lựa chọn **Chọn file Sale**, **Chọn file QC**, **Nhập thủ công**. Khi chọn một cách nhập, các cách nhập khác ẩn đi; **← Quay lại** trở về màn hình chọn nguồn. File đối chiếu chỉ hiện trong chế độ QC hoặc nhập thủ công. Danh sách sheet dùng toàn bộ chiều rộng màn hình, xếp thành nhiều cột và chỉ cuộn riêng nếu có hơn tám hàng. Sau khi xem trước, hai khung **Nguồn** và **Kết quả** hiển thị cạnh nhau; thanh dưới giữ nút **Lưu phiếu hoàn tất...** trong tầm nhìn. Khi cửa sổ hẹp, các khung xếp dọc.

## Chức năng

### Nhập từ file Sale

1. Chọn **Chọn file Sale**, rồi nhấn **Chọn file Sale...** (file Sale có đuôi `.xlsx`).
2. Sau khi chọn file, ứng dụng hiển thị danh sách sheet kèm số mã ở mỗi sheet. Tick **một hoặc nhiều sheet** cần lấy giá trị; chỉ các sheet được tick mới được đọc. Có thể dùng **Chọn tất cả** hoặc **Bỏ chọn tất cả**.
3. Nhấn **Xem trước · N sheet**, kiểm tra kết quả, rồi nhấn **Lưu phiếu hoàn tất...** khi đã đúng.
4. Ứng dụng đọc các giá trị khác trống ở cột **K**, bắt đầu từ **K5** trở xuống, cắt khoảng trắng hai đầu và giữ đúng thứ tự.
5. Cột **D** của phiếu được tạo theo quy tắc `55 + mã dự án (K)`, còn cột **H** giữ mã dự án. Tên hàng ở cột **E** lấy từ **Tên hàng (L)** của Sale; không sao chép các cột ngày D/E của file Sale.
6. Sau khi đọc mã, ứng dụng tạo file xem trước `.xlsx` trong thư mục `previews` cạnh EXE; nếu không xác định được vị trí EXE thì dùng thư mục tạm. Ứng dụng chỉ mở hộp lưu khi bạn nhấn **Lưu phiếu hoàn tất...** ở bước 02.

### Nhập từ file QC

1. Chọn **Chọn file QC**, rồi nhấn **Chọn file QC...** (file QC có đuôi `.xlsx`).
2. Ứng dụng hiển thị danh sách sheet. Mỗi sheet được xem là một dự án; tick **một hoặc nhiều sheet** cần import. Có thể dùng **Chọn tất cả** hoặc **Bỏ chọn tất cả**.
3. Nhấn **Xem trước · N sheet**, kiểm tra kết quả, rồi nhấn **Lưu phiếu hoàn tất...** khi đã đúng.
4. Ứng dụng cắt khoảng trắng hai đầu của **tên sheet** và ghi vào cột **H (Dự án)**. Nếu đã chọn file so sánh, **D = 55 + mã dự án** và **E** lấy từ cột AE; không đọc cột K/L như file Sale.
5. File QC gốc không bị ghi đè; kết quả được lưu thành file `.xlsx` mới.

### File so sánh MKAC

1. Nhấn **Chọn file đối chiếu .xlsx / .xlsm** và chọn file `MKAC_年度設備納入日程_Kế hoạch máy (2).xlsm` (hoặc bản `.xlsx` tương ứng).
2. Ứng dụng đọc sheet **Danh sách máy**: mã dự án ở cột **B**, tên dự án ở cột **AE**. Dòng placeholder `-` được bỏ qua; nếu mã bị lặp, ứng dụng lấy dòng đầu tiên.
3. File so sánh được áp dụng cho **nhập tay và import QC**: so khớp không phân biệt hoa/thường và khoảng trắng hai đầu. **D = 55 + mã dự án**; **E = AE** khi mã khớp, còn trống nếu chưa khớp. Các cột khác giữ quy tắc giống import Sale.
4. Có thể chọn file so sánh trước hoặc sau khi nhập/import. Nếu đang có danh sách, ứng dụng cập nhật lại danh sách xem trước và tạo file xem trước mới.
5. File so sánh chỉ được đọc, không bị ghi đè.

### Nhập thủ công

- Chọn **Nhập thủ công**, rồi nhập một mã hoặc dán nhiều mã, phân tách bằng dấu `,`, dấu `;` hoặc xuống dòng.
- Nhấn **Áp dụng & xem trước** để cập nhật danh sách và tạo bản nháp; sau khi kiểm tra, nhấn **Lưu phiếu hoàn tất...** ở bước 02.
- Nếu sửa ô mã sau khi áp dụng, cần áp dụng lại trước khi xuất; ứng dụng không cho xuất danh sách cũ khi ô nhập tay còn thay đổi chưa áp dụng.
- Chưa chọn file so sánh thì **D/E để trống**. Khi đã chọn file so sánh MKAC, áp dụng quy tắc cột B/AE như phần trên.

### Tạo phiếu Excel

1. Sau khi import hoặc áp dụng mã thủ công, nhấn **Mở bản nháp trong Excel** để chỉnh sửa file xem trước. Chỉnh sửa và lưu file trong Excel trước khi xuất.
2. Nhấn **Lưu phiếu hoàn tất...** và chọn tên file kết quả `.xlsx`. Ứng dụng sao chép file xem trước hiện tại nên giữ nguyên các thay đổi đã lưu trong Excel; không được chọn trùng file xem trước, file mẫu hoặc file nguồn.
3. Ứng dụng xóa dữ liệu dự án cũ trong vùng dữ liệu của mẫu và chỉ ghi các dòng từ Sale, QC hoặc nhập tay, bắt đầu tại **H13**. Mã trùng trong chính danh sách nhập bị loại.
4. Với Sale, các dòng mới được ghi **D = 55 + mã dự án**, **E = Tên hàng (L)**. Với QC và nhập thủ công, khi đã chọn file so sánh thì **D = 55 + mã dự án**, **E = AE** nếu mã khớp; chưa chọn file hoặc chưa khớp thì **E để trống**. Các cột khác được ghi **F = pcs**, **I = Bình thường**, **H = mã/tên dự án**; **J** để trống và cho nhập tay.
5. **G** mặc định `1` và có danh sách chọn `1, 2, 3, 4, 5`; **I** mặc định `Bình thường` và có danh sách chọn `Bình thường`, `Bất thường`, `Chưa hoàn thành`; **K** có `STI`, `PMA`, `FBT`, `MKAC`, `Trung Hưng` và để trống. **J** cũng để trống để người dùng nhập tay.
6. Các dòng nhập liệu chưa dùng trong vùng mẫu sẽ bị xóa và phần ký tên dịch lên ngay sau dòng nguồn. Nếu số dòng nguồn vượt vùng dữ liệu của mẫu, ứng dụng tự chèn thêm dòng trước phần ký tên, sao chép định dạng và cập nhật vùng in.
7. Ứng dụng chặn ghi đè file mẫu mặc định, file Sale/QC và file so sánh đã chọn làm nguồn.

## Tạo gói cài đặt cho máy Windows khác

Sau khi biên dịch, chạy `./package.ps1 -Build` trong thư mục dự án để tạo **một file** `dist/Phieu_nhap_kho_setup.exe`. Chép file này sang máy Windows 10/11 và nhấp đúp để cài; không cần giải nén ZIP. Ứng dụng được cài cho người dùng hiện tại ở `%LOCALAPPDATA%\PhieuNhapKho`, có shortcut Desktop/Start và mục gỡ trong Windows Settings > Apps. Không cần cài Rust trên máy đích; bộ cài chưa ký số nên Windows có thể hiển thị cảnh báo SmartScreen. File xem trước được giữ lại khi gỡ.

Nếu Windows chặn tiến trình khi chạy trực tiếp từ thư mục `Downloads`, hãy sao chép bộ cài sang một thư mục khác (ví dụ `Documents`) rồi chạy lại. Không cần tắt SmartScreen, Defender hoặc dùng Execution Policy Bypass.

Icon nhập kho được tạo từ `installer/make_icon.py` bằng Python tiêu chuẩn, không cần cài thêm thư viện. Khi thay đổi thiết kế icon, chạy `python -I ./installer/make_icon.py` rồi tạo lại bộ cài.

## Biên dịch từ mã nguồn

```powershell
cd PhieuNhapKhoRust
.\build.ps1 build --release
```

Script dùng thư mục build ngắn ở `%USERPROFILE%\pnk-target` để tránh lỗi MSVC `D8050` khi đường dẫn thư mục `target` quá dài. File biên dịch sẽ ở `%USERPROFILE%\pnk-target\release\phieu_nhap_kho.exe`. Bản bàn giao trong `dist/` không tự cập nhật khi build.

## Kiểm thử

```powershell
.\build.ps1 test
```


Các kiểm thử bao gồm phân tách mã thủ công, đọc cột K/L từ các sheet được chọn, import QC từ tên sheet, đọc cột B/AE của file so sánh, áp dụng so khớp cho nhập tay/QC, lọc trùng trong danh sách nguồn, thay dòng dữ liệu cũ, xóa/chèn dòng trước phần ký tên, danh sách chọn, chặn ghi đè file nguồn và không xuất danh sách cũ khi mã nhập tay chưa áp dụng.

## Quy tắc với file đã cung cấp

Với file `DANH SÁCH HẢI QUAN VÀ GIAO MÁY THÁNG 12.xlsx` (65 mã), bản mới sẽ ghi các dòng từ nguồn bắt đầu tại **H13**, không giữ 19 dòng mã cũ của mẫu. Nếu 65 mã đều khác nhau, dòng cuối là **H77** và phần ký tên chuyển xuống dòng 78.

`Ket_qua_vi_du.xlsx` là kết quả của phiên bản trước và chưa được tạo lại sau thay đổi này.

Đã kiểm tra hàm đọc/import QC với `Form Check OQC.xlsx`: file hiện có một sheet tên `Mã Dự Án`, nên kết quả import là một dự án có H = `Mã Dự Án`; D/E sẽ được điền từ file so sánh nếu mã khớp. Với file QC thực tế, tên mỗi sheet cần là tên/mã dự án cần đưa vào phiếu.

Đã kiểm tra đọc trực tiếp file `MKAC_年度設備納入日程_Kế hoạch máy (2).xlsm`: sheet **Danh sách máy** được đọc đúng cột B/AE; các mã cần so sánh đều khớp cột B và lấy tên từ AE.

## Giới hạn

Ứng dụng đọc/ghi phiếu định dạng `.xlsx` và luôn dùng mẫu mặc định `Thamkhao.xlsx` đã chuyển đổi từ `Thamkhao.xls`; không có phần chọn mẫu trong giao diện. File so sánh `.xlsm/.xlsx` chỉ được đọc. File `.xls` gốc, file Sale/QC gốc và file so sánh gốc không bị ghi đè.
