---
title: hidden front matter
---
# Macdown — trình đọc Markdown

Một app **nhanh**, *gọn nhẹ* và đẹp cho macOS, viết bằng Rust. Hỗ trợ `inline code`, ~~gạch ngang~~, [liên kết](https://www.rust-lang.org) và chú thích.[^1]

![Icon](icon-preview.png)

## Tính năng

- [x] Tô màu cú pháp cho code
- [x] Chế độ sáng / tối theo hệ thống
- [ ] Xuất PDF

> [!TIP]
> Nhấn **⌘\\** để mở mục lục, **⌘F** để tìm kiếm.

> Một trích dẫn bình thường, để xem kiểu chữ trông thế nào.

## Code

```rust
fn main() {
    let name = "Macdown";
    println!("Hello from {name}!");
}
```

```js
const sum = (a, b) => a + b; // arrow
```

## Bảng

| Tính năng | Trạng thái | Ghi chú |
|-----------|:----------:|---------|
| Render    | ✅ | pulldown-cmark |
| Highlight | ✅ | syntect |
| Reload    | ✅ | notify |

### Mục con

Văn bản dài để thử độ dễ đọc. Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Xem thêm [phần Code](#code) hoặc [file khác](other.md).

[^1]: Đây là chú thích.
