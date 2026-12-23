# U-Masaki-ta Portfolio

個人開発と写真を紹介するポートフォリオです。画面本体と写真操作は Rust / Leptos のCSRで実装しています。Trunk でWebAssemblyにビルドし GitHub Pages で公開します。サーバー・データベース・外部トラッキングは利用しません。

## ローカル実行

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked --version 0.22.3
trunk serve
```

## 検証・ビルド

```sh
cargo fmt --check
cargo test --lib
cargo check --target wasm32-unknown-unknown
trunk build --release --public-url /
```

## 写真の追加
公開を許可した写真のコピーを縮小し、EXIF・GPSなどの撮影情報を削除して `static/photos/` に配置します。
`src/lib.rs` の `PHOTOS` 配列に画像パス（photos/…）、タイトル、分類、代替テキストを追加します。個人情報や未許可の写真はコミットしません。

## GitHub Pages
Settings → Pages → Source: GitHub Actions。main の更新か手動実行でテスト、WASM ビルド、Pages へのデプロイを行います。公開リポジトリに秘密情報を含めないでください。既存のプライベートリポジトリには変更を加えません。
