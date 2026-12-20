# Penghapusan Objek Bergerak pada Video Webcam Real-Time

Program untuk makalah IF2123 Aljabar Linier dan Geometri. Objek yang bergerak di depan webcam dihapus dari tampilan dengan memproyeksikan setiap frame ke subruang latar belakang berbasis SVD.

## Kebutuhan

- Rust 1.85 atau lebih baru
- Webcam yang mendukung resolusi 640 × 480
- Diuji pada Windows

## Menjalankan

Mode biasa:
```
cargo run --release
```

Mode dua tampilan, dengan webcam asli di kiri dan hasil penghapusan objek di kanan:
```
cargo run --release -- --dual
```

## Parameter

Parameter diatur lewat konstanta di bagian atas `src/main.rs`:

| Konstanta | Nilai _default_ | Keterangan |
|---|:-:|---|
| `N` | `30` | Banyak frame terakhir yang disimpan sebagai kolom matriks M |
| `K` | `1` | Banyak vektor singular dominan yang membentuk subruang latar |
| `TAU` | `20.0` | Ambang selisih grayscale; piksel dengan \|m − ℓ\| > `TAU` ditandai sebagai objek |
| `DILATION_RADIUS` | `7` | Jari-jari dilasi r; mask diperlebar dengan jendela (2r + 1) × (2r + 1) |
