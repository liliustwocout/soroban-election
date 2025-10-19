# Hướng dẫn Debug Freighter Wallet

## Vấn đề thường gặp

### 1. Freighter Wallet không được nhận diện

**Triệu chứng:**
- Web hiển thị "Freighter wallet not detected"
- Button "Connect Freighter Wallet" bị disable
- Debug info hiển thị "Not found" cho window.freighter

**Nguyên nhân có thể:**
1. Extension chưa được cài đặt
2. Extension chưa được kích hoạt
3. Extension chưa được refresh sau khi cài đặt
4. Trình duyệt chặn extension
5. Extension bị lỗi

**Cách khắc phục:**

#### Bước 1: Kiểm tra Extension
1. Mở Developer Tools (F12)
2. Vào tab Console
3. Gõ: `window.freighter`
4. Nếu trả về `undefined`, extension chưa được load

#### Bước 2: Cài đặt Extension
1. Truy cập https://www.freighter.app/
2. Click "Download" và chọn trình duyệt
3. Cài đặt từ Chrome Web Store/Firefox Add-ons
4. **Quan trọng**: Restart trình duyệt sau khi cài đặt

#### Bước 3: Kích hoạt Extension
1. Click vào icon extension trên thanh toolbar
2. Đảm bảo extension được "Enabled"
3. Nếu có popup yêu cầu permission, chọn "Allow"

#### Bước 4: Refresh và Test
1. Refresh trang web
2. Click "Refresh Detection" button
3. Kiểm tra Debug Information

### 2. Extension được nhận diện nhưng không connect được

**Triệu chứng:**
- Debug info hiển thị "Found" cho window.freighter
- Nhưng khi click "Connect Wallet" bị lỗi

**Nguyên nhân:**
1. Extension chưa được unlock
2. Chưa có account trong Freighter
3. Network không đúng

**Cách khắc phục:**
1. Mở Freighter extension
2. Unlock wallet bằng password
3. Tạo account mới nếu chưa có
4. Đảm bảo đang ở network Testnet

### 3. Contract Client không khởi tạo được

**Triệu chứng:**
- Wallet connect thành công
- Nhưng không thể thực hiện transaction

**Nguyên nhân:**
1. RPC URL không đúng
2. Contract chưa được deploy
3. Network configuration sai

**Cách khắc phục:**
1. Kiểm tra RPC URL trong code
2. Đảm bảo contract đã được deploy
3. Kiểm tra network configuration

## Debug Commands

Mở Developer Console và chạy các lệnh sau:

```javascript
// Kiểm tra Freighter extension
console.log('window.freighter:', window.freighter);
console.log('window.stellar:', window.stellar);

// Kiểm tra network
console.log('Current network:', window.freighter?.getNetwork?.());

// Kiểm tra connection
window.freighter?.isConnected?.().then(console.log);
```

## Troubleshooting Checklist

- [ ] Extension đã được cài đặt
- [ ] Extension đã được kích hoạt
- [ ] Trình duyệt đã được restart sau khi cài đặt
- [ ] Freighter wallet đã được unlock
- [ ] Có ít nhất 1 account trong Freighter
- [ ] Đang ở network Testnet
- [ ] RPC URL đúng
- [ ] Contract đã được deploy

## Liên hệ hỗ trợ

Nếu vẫn gặp vấn đề, hãy:
1. Chụp screenshot Debug Information
2. Copy log từ Console
3. Gửi thông tin cho developer
