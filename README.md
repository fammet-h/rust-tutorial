# Rust チュートリアル

Rustの文法、所有権、標準ライブラリを段階的に学ぶ教材です。

## 試験ページ

Rust Mini Testでは、次の3レベルから選び、順番通りまたはシャッフルで出題できます。各レベル40問です。

- **入門** — Rustの変数・型・制御構造、データ構造、所有権、構造体、エラー処理、Cargoなど。
- **基礎** — Rust文法、制御構造、データ構造、モジュール、入出力、Result、標準ライブラリ。
- **実践** — Rustの言語仕様、型、テキスト・時刻・ファイル処理、アルゴリズム、テスト、デバッグなど。

問題はAIで作成した独自問題です。設定は [`exams/introduction.yaml`](exams/introduction.yaml)、[`exams/basic.yaml`](exams/basic.yaml)、[`exams/practical.yaml`](exams/practical.yaml) にあります。各解説に関連するドキュメントへのリンクを付けています。

## 試験ページをローカルで起動

Docker と Docker Compose v2.17以降を用意し、リポジトリのルートで実行します。

```sh
docker compose -f docker-compose.site.yaml up --build -d
```

ブラウザーで <http://localhost:8080> を開きます。TrunkがRust/WASMアプリをビルドし、ソースの変更を監視します。

## ノートブックを起動

```sh
docker compose -f docker-compose.notebook.yaml up --build -d
```

ブラウザーで <http://localhost:8888> を開きます。ノートブックはRustカーネル `evcxr_jupyter` を使います。各ノートブックには、そのレベルの全40問について選択肢・正解・解説・Rust公式ドキュメントのリンクと、問題ごとに実行できるRustコードセルを収録しています。

- [入門 Rust 問題解説](notebooks/rust-introduction.ipynb)
- [基礎 Rust 問題解説](notebooks/rust-basic.ipynb)
- [実践 Rust 問題解説](notebooks/rust-practical.ipynb)

## GitHub Pages

試験画面のタイトル、サブタイトル、本文、ブランド名、リンク、表示言語・バージョンは [`site/config.yaml`](site/config.yaml) で設定します。

`.github/workflows/pages.yml` が `main` へのpush時にLeptosアプリをWebAssemblyへビルドして公開します。リポジトリの **Settings → Pages → Build and deployment** でSourceを **GitHub Actions** に設定してください。
