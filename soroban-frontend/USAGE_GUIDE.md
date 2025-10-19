# Hướng dẫn sử dụng Soroban Election App

## 🚀 Cách sử dụng ứng dụng

### Bước 1: Cài đặt Freighter Wallet
1. Truy cập https://www.freighter.app/
2. Click "Download" và chọn trình duyệt của bạn
3. Cài đặt extension từ Chrome Web Store/Firefox Add-ons
4. **Quan trọng**: Restart trình duyệt sau khi cài đặt

### Bước 2: Thiết lập Freighter Wallet
1. Mở Freighter extension
2. Tạo wallet mới hoặc import wallet hiện có
3. Unlock wallet bằng password
4. Chuyển sang **Testnet** network
5. Tạo account mới nếu chưa có (cần testnet XLM)

### Bước 3: Sử dụng ứng dụng

#### 3.1 Kết nối Wallet
- Mở ứng dụng tại `http://localhost:4322/`
- Click "Connect Freighter Wallet"
- Chấp nhận permission request từ Freighter
- Kiểm tra thông tin wallet hiển thị

#### 3.2 Đăng ký Voter
1. Nhập Voter ID (ví dụ: "voter1", "alice", "bob")
2. Click "Register"
3. Ký transaction trong Freighter popup
4. Chờ confirmation

#### 3.3 Bỏ phiếu
1. Nhập Voter ID (phải đã đăng ký)
2. Nhập tên candidate (ví dụ: "candidate1", "alice", "bob")
3. Click "Vote"
4. Ký transaction trong Freighter popup
5. Chờ confirmation

#### 3.4 Xem kết quả
1. Click "Get Results"
2. Xem danh sách candidates và số phiếu

## 🔧 Troubleshooting

### Lỗi "Freighter wallet not detected"
- Kiểm tra extension đã được cài đặt và kích hoạt
- Restart trình duyệt
- Click "Refresh Detection"

### Lỗi "Failed to connect wallet"
- Đảm bảo Freighter đã được unlock
- Kiểm tra network đang ở Testnet
- Có ít nhất 1 account trong Freighter

### Lỗi "Transaction failed"
- Kiểm tra account có đủ XLM để trả phí
- Đảm bảo voter đã được đăng ký trước khi vote
- Mỗi voter chỉ được vote 1 lần

### Lỗi "Contract not found"
- Kiểm tra contract ID trong code
- Đảm bảo contract đã được deploy trên Testnet

## 📋 Workflow Demo

### Scenario 1: Election với 2 candidates
1. **Setup**: Connect wallet
2. **Register voters**: 
   - Register "alice" 
   - Register "bob"
   - Register "charlie"
3. **Vote**:
   - Alice votes for "candidate1"
   - Bob votes for "candidate2" 
   - Charlie votes for "candidate1"
4. **Results**: 
   - candidate1: 2 votes
   - candidate2: 1 vote

### Scenario 2: Test duplicate voting
1. Register "voter1"
2. Vote for "candidate1" (should succeed)
3. Try to vote again for "candidate2" (should fail)
4. Check results - should only show 1 vote for candidate1

## 🎯 Features

### ✅ Đã hoàn thành
- [x] Freighter wallet detection
- [x] Wallet connection
- [x] Voter registration
- [x] Voting system
- [x] Results display
- [x] Error handling
- [x] UI/UX improvements
- [x] Debug information

### 🔄 Có thể cải tiến
- [ ] Real-time results update
- [ ] Vote history
- [ ] Admin functions
- [ ] Vote deadline
- [ ] Candidate management

## 🛠️ Technical Details

- **Frontend**: Astro + Svelte
- **Blockchain**: Stellar Testnet
- **Wallet**: Freighter
- **Contract**: Soroban smart contract
- **Network**: Testnet (Test SDF Network)

## 📞 Support

Nếu gặp vấn đề:
1. Kiểm tra Debug Information
2. Xem Console logs (F12)
3. Tham khảo FREIGHTER_DEBUG.md
4. Liên hệ developer với thông tin lỗi chi tiết
