# JSON ビューア

Windows 用の軽量な JSON ビューアです。Rust で書かれています。`.json` / `.jsonl` / `.ndjson` ファイルをダブルクリックすると、ツリー形式で表示します。閲覧専用で、ファイルを書き換えることはありません。

![スクリーンショット](docs/screenshot.png)

中文说明：[README.zh-CN.md](README.zh-CN.md)

## 特長

- 単一の `jsonview.exe` で動作し、Chrome（または Edge）のアプリウィンドウに表示
- 大きな整数、`19.90` のような数値、キーの順序、重複キーを原文どおりに表示
- コメントや末尾のカンマを含む JSON（`tsconfig.json` など）も表示可能。書式エラーは行と列を表示
- ほかのプログラムがファイルを変更すると、展開状態を保ったまま自動で再読み込み
- 画面表示は日本語（既定）、英語、中国語に対応。右上のメニューで切り替えると、次回以降も同じ言語で表示
- UTF-8 と BOM 付き UTF-16 に対応

## 動作環境

- Windows 10 / 11
- Chrome または Edge

## インストール

管理者権限は不要です。現在のユーザーのレジストリに、`.json` / `.jsonl` / `.ndjson` を開くプログラムの候補として登録します。

### ビルド済みの exe を使う

1. [Releases](https://github.com/xiaonaofua/JSONViewer/releases) から `jsonview.exe` をダウンロードし、固定のフォルダーに置く（登録後は移動しないでください）
2. そのフォルダーでターミナルを開き、`.\jsonview.exe --install` を実行する
3. 任意の `.json` を右クリック →「プログラムから開く」→「別のプログラムを選択」→「JSON ビューア」→「常に使う」を選ぶ

exe にはコード署名がないため、Windows の警告が表示されることがあります。

### ソースからビルドする

[Rust](https://rustup.rs/) が必要です。JSON ビューアのウィンドウをすべて閉じてから実行してください。

```powershell
powershell -ExecutionPolicy Bypass -File release.ps1
```

ビルド、アイコンの埋め込み、`%LOCALAPPDATA%\Programs\jsonview\` へのコピー、登録までを行います。その後、上の手順 3 を行ってください。

ビルドだけを行う場合は `-BuildOnly` を付けます。

### アンインストール

`jsonview.exe --uninstall` を実行すると登録を解除します。その後、exe を削除してください。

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

- ローカルサーバーは 127.0.0.1 だけで待ち受け、内容の読み取りにはランダムなトークンが必要です
- ウィンドウを閉じると本体は自動で終了します。次回を速く開くため、ブラウザーのプロセスはバックグラウンドに残ります
- [Markdown ビューア](https://github.com/xiaonaofua/markdownViewer)がある場合は、そのブラウザープロファイル（`%LOCALAPPDATA%\mdview\chrome-profile`）を共用します
- 環境変数 `JSONVIEW_NO_BROWSER=1` を設定すると、ブラウザーを開かずに URL だけを出力します（テスト用）
- `python tools/make_icon.py` でアイコンを再生成できます（Pillow が必要）
- 選択した言語は `%LOCALAPPDATA%\jsonview\lang.txt` に保存されます（アンインストール時に削除）

## ライセンス

[MIT](LICENSE)。使用している Rust ライブラリのライセンスは [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) をご覧ください。
