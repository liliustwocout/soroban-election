# Hướng dẫn cài đặt Freighter Wallet Extension

## 🚨 **Vấn đề hiện tại**
Debug information cho thấy:
- `window.freighter: Not found`
- `window.stellar.freighter: Not found`
- `Extension detected: No`

Điều này có nghĩa là **Freighter extension chưa được cài đặt** hoặc **chưa được kích hoạt**.

## 📋 **Các bước cài đặt Freighter Wallet**

### Bước 1: Truy cập trang chủ Freighter
1. Mở trình duyệt và truy cập: https://www.freighter.app/
2. Click nút **"Download"** màu xanh

### Bước 2: Chọn trình duyệt
Chọn trình duyệt bạn đang sử dụng:

#### 🌐 **Chrome/Edge (Chromium)**
1. Click **"Chrome Web Store"**
2. Click **"Add to Chrome"**
3. Click **"Add extension"** trong popup xác nhận

#### 🦊 **Firefox**
1. Click **"Firefox Add-ons"**
2. Click **"Add to Firefox"**
3. Click **"Add"** trong popup xác nhận

### Bước 3: Kích hoạt Extension
1. Tìm icon Freighter trên thanh toolbar (góc trên bên phải)
2. Click vào icon Freighter
3. Nếu có popup yêu cầu permission, click **"Allow"**

### Bước 4: Tạo Wallet (nếu chưa có)
1. Mở Freighter extension
2. Click **"Create New Wallet"** hoặc **"Import Wallet"**
3. Lưu seed phrase an toàn
4. Đặt password cho wallet

### Bước 5: Chuyển sang Testnet
1. Trong Freighter, click vào dropdown network
2. Chọn **"Testnet"** thay vì Mainnet
3. Đảm bảo đang ở Testnet

### Bước 6: Test Extension
1. Quay lại trang web: `http://localhost:4322/`
2. Refresh trang (F5)
3. Kiểm tra Debug Information:
   - `window.freighter: Found` ✅
   - `Extension detected: Yes` ✅
   - `Status: Ready to connect` ✅

## 🔧 **Troubleshooting**

### Nếu extension không hiển thị:
1. **Restart trình duyệt** hoàn toàn
2. Kiểm tra extension có được enable không
3. Thử disable/enable extension

### Nếu vẫn không detect được:
1. Mở Developer Tools (F12)
2. Vào tab Console
3. Gõ: `window.freighter`
4. Nếu trả về `undefined`, extension chưa load

### Nếu có lỗi permission:
1. Click vào icon extension
2. Tìm setting "Allow access to file URLs"
3. Bật option này

## ✅ **Kiểm tra thành công**

Khi cài đặt thành công, bạn sẽ thấy:
- Button "Connect Freighter Wallet" không bị disable
- Debug Information hiển thị "Found" cho window.freighter
- Có thể click "Connect Wallet" và kết nối thành công

## 🆘 **Cần hỗ trợ?**

Nếu vẫn gặp vấn đề:
1. Chụp screenshot Debug Information
2. Copy log từ Console (F12)
3. Gửi thông tin cho developer

---

**Lưu ý quan trọng:** Extension phải được cài đặt và kích hoạt trước khi web có thể kết nối được!
