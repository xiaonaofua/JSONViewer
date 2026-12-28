# JSON ビューア

**日本語** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Windows 用の軽量な JSON ビューアです。`.json` / `.jsonl` / `.ndjson` ファイルをダブルクリックするだけで、見やすいツリー形式で表示します。閲覧専用なので、ファイルを誤って書き換える心配がありません。

**[⬇ jsonview.exe をダウンロード](https://github.com/xiaonaofua/JSONViewer/releases/latest/download/jsonview.exe)**（Windows 10 / 11、約 0.5 MB、無料）

![スクリーンショット](docs/screenshot.png)

## 特長

- **かんたん**：exe を 1 つダウンロードしてダブルクリックするだけ
- **広告なし・無料**：ソースコードも公開しています（MIT ライセンス）
- **軽い**：exe は約 0.5 MB
- **速い**：起動から表示まで約 0.3 秒（ブラウザーがバックグラウンドで起動していない場合は約 0.7 秒。Core i5-8365U / メモリ 8 GB のノート PC で、小さなファイルを開いたときの実測値）
- **ファイルを外部に送信しない**：内容の処理はすべて自分の PC の中で行います
- 大きな整数、`19.90` のような数値、キーの順序、重複キーを原文どおりに表示
- コメントや末尾のカンマを含む JSON（`tsconfig.json` など）も表示可能。書式エラーは行と列を表示
- ほかのプログラムがファイルを変更すると、展開状態を保ったまま自動で再読み込み
- UTF-8 と BOM 付き UTF-16 に対応
- 日本語（既定）、英語、中国語の画面表示。右上のメニューで切り替え

## インストール

プログラミングの知識や管理者権限は不要です。

1. [jsonview.exe をダウンロード](https://github.com/xiaonaofua/JSONViewer/releases/latest/download/jsonview.exe)する
2. ダウンロードした exe をダブルクリックし、確認画面で「はい」をクリックする
3. 任意の `.json` ファイルを右クリック →「プログラムから開く」→「別のプログラムを選択」→「JSON ビューア」→「常に使う」を選ぶ

これで、`.json` ファイルをダブルクリックするだけで開けるようになります。ダウンロードした exe は削除してかまいません。

> **Windows の警告が表示された場合**
> この exe にはコード署名がないため、「Windows によって PC が保護されました」と表示されることがあります。このページからダウンロードしたものであれば、「詳細情報」→「実行」で続行できます。心配な場合は、[Releases](https://github.com/xiaonaofua/JSONViewer/releases) の `jsonview.exe.sha256` でファイルを確認するか、ソースからビルドしてください。

**更新**：ウィンドウをすべて閉じ、新しい exe をダウンロードしてダブルクリックします。

**アンインストール**：インストールしたものと同じバージョンの exe をもう一度ダブルクリックし、「はい」をクリックします。exe が手元にない場合は、`%LOCALAPPDATA%\Programs\jsonview\jsonview.exe` をダブルクリックしてください。

## 動作環境

- Windows 10 / 11
- Chrome または Edge（表示に使用します。Edge は通常、Windows に付属しています）

## 操作方法

| 操作 | 方法 |
|------|------|
| 展開 / 折りたたみ | 三角をクリック、行をダブルクリック、Enter、← → |
| 下の階層もまとめて展開 / 折りたたみ | Alt + 三角をクリック |
| N 階層目まで展開 | 数字キー 1～9 |
| 移動 | ↑ ↓ PageUp PageDown Home End |
| キーと値を検索 | Ctrl+F。Enter / Shift+Enter または F3 / Shift+F3 で移動、Esc でクリア |
| 選択した値をコピー（オブジェクトと配列は整形） | Ctrl+C |

## 補足

- ウィンドウを閉じると本体は自動で終了します。次回を速く開くため、ブラウザーのプロセスはバックグラウンドに残ります
- ローカルサーバーは 127.0.0.1 だけで待ち受け、内容の読み取りにはランダムなトークンが必要です
- 設定とブラウザーのデータは `%LOCALAPPDATA%\jsonview` に保存されます。[MD ビューア](https://github.com/xiaonaofua/markdownViewer)がある場合は、そのブラウザーのデータ（`%LOCALAPPDATA%\mdview\chrome-profile`）を共用します
- Markdown ファイルには [MD ビューア](https://github.com/xiaonaofua/markdownViewer) をどうぞ

## 開発者向け

[Rust](https://rustup.rs/) が必要です。

```powershell
powershell -ExecutionPolicy Bypass -File release.ps1
```

ビルド、アイコンの埋め込み、`%LOCALAPPDATA%\Programs\jsonview\` へのコピー、登録までを行います。ウィンドウをすべて閉じてから実行してください。`-BuildOnly` を付けるとビルドだけを行います（`cargo build --release` だけでは exe にアイコンが付きません）。

- `jsonview.exe --install` / `--uninstall`：exe をコピーせず、その場所のまま登録 / 登録解除
- 環境変数 `JSONVIEW_NO_BROWSER=1`：ブラウザーを開かず、トークン付きの URL だけを標準出力に表示（テスト用）
- `python tools/make_icon.py`：アイコンを再生成（Pillow が必要）

## ライセンス

[MIT](LICENSE)。サードパーティのライセンスは [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) をご覧ください。
