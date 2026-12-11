# Slither Security Lab への貢献

[English](CONTRIBUTING.md) | 日本語

この Lab を一緒に育ててくれてありがとうございます。
次のような貢献を歓迎しています。

- 新しい課題（detector）の追加
- 課題の説明や README の改善、誤字の修正
- 英語と日本語の翻訳の改善
- 不具合の報告と修正
- 使いにくい点の報告

参加する人はみな [行動規範](docs/ja/CODE_OF_CONDUCT.md) を守ってください。

小さな修正なら、Issue を立てずにプルリクエストを送ってかまいません。
新しい課題や大きな変更は、先に Issue で相談してもらえると、作業が重なりにくくなります。

## 開発環境

README の「準備」に加えて、Rust 1.88 以降が必要です。
課題の結果は Slither と solc の版で変わることがあるため、次の版で確かめています。

| ツール | 版 |
| --- | --- |
| Python | 3.10 |
| slither-analyzer | 0.11.6 |
| crytic-compile | 0.4.2 |
| solc-select | 1.2.0 |
| solc | 0.8.20（一部の課題は 0.8.24、0.5.17、0.5.9、0.4.26、0.4.22、0.4.4 も） |

## 課題を追加する

課題は「脆弱なコントラクト」と「修正版」の組で、`catalog.json` の 2 手順になります。
脆弱版では指定の detector が警告を 1 件以上出し、修正版では 0 件になることがクリアの条件です。

### 1. detector を選ぶ

Slither 0.11.6 の detector は、`name-reused` を除いてすべて課題になっています。
新しい課題の対象は、新しい版の Slither で増えた detector です。課題のない detector は `./lab check` が一覧にします（[新しい Slither に上げる](#新しい-slither-に上げる)を参照）。
課題のある detector の課題をよくしたいときは、2 つめを足さずにその課題を直してください。
説明は Lab の中で `help <detector>` と打つか、[Detector Documentation](https://github.com/crytic/slither/wiki/Detector-Documentation) で読めます。

- 課題は、`slither --list-detectors` が示す detector の影響度（Impact）の章に入れる。入門の章は決まった導入なので増やさない
- なぜ危険かを短いコードで示し、修正の仕方を一つに決めて、修正版で警告が 0 件になるようにする
- 課題で再現できない detector は、理由を添えて README と `src/check.rs` の `EXCLUDED` に載せる（`name-reused` と同じ扱い）

### 2. コントラクトを書く

`lessons/` に、detector 名を付けたディレクトリを作ります。

```text
lessons/<detector>/
├── README.md       英語
├── README.ja.md    日本語
├── vulnerable.sol
└── fixed.sol
```

コントラクトは次の決まりに合わせてください。

- 先頭に `// SPDX-License-Identifier: AGPL-3.0-only` と `pragma solidity 0.8.20;` を書く
- 古いコンパイラは、コンパイラのバグや新しい版では禁止された書き方など、detector が必要とするときだけ使う。pragma で版を一つに固定し、そうした理由を README に書く。初めて使う版なら、両方の README と `.github/workflows/ci.yml` の `solc-select install` の行に加える
- ファイルが複数要るときは同じディレクトリに置き、`vulnerable.sol` や `fixed.sol` から import する
- 画面左のコード欄に収まるよう、30 行程度まで、1 行 70 文字程度までにする
- `vulnerable.sol` と `fixed.sol` の差は、問題の箇所だけにする
- 外部のライブラリには依存しない

### 3. README を書く

英語の `README.md` と日本語の `README.ja.md` を、既存の課題（たとえば [lessons/suicidal/README.ja.md](lessons/suicidal/README.ja.md)）と同じ形で書きます。
見出しのすぐ下に、もう一方の言語へのリンク（`English | [日本語](README.ja.md)` など）を置きます。

1. 何が危険で、修正版で何を変えたか
2. 通常のシェルで試すコマンド
3. 補足（警告が消えても安全とは限らない点など）
4. Detector Documentation の該当箇所へのリンク

リンクのアンカーは、`slither --list-detectors-json` の `wiki_url` と同じにしてください。

そのうえで、リポジトリ直下の `README.md` と `README.ja.md` の章の表に、課題の README の見出しを使って 1 行足し、章の手順と detector の数、全体の数も直します。

片方の言語でしか書けない場合は、プルリクエストにそう書いてください。もう一方はメンテナーが手伝います。

### 4. catalog.json に手順を足す

脆弱版と修正版の 2 手順を、その課題の章の末尾に追加します。

```json
{
  "id": "<detector>-vulnerable",
  "chapter": "high",
  "title": { "en": "Short title", "ja": "短い見出し" },
  "instruction": {
    "en": "What to look at, in one sentence.",
    "ja": "何を調べるかを 1 文で。"
  },
  "target": "lessons/<detector>/vulnerable.sol",
  "solc": "0.8.20",
  "sample": null,
  "explanation": {
    "en": "Which part of the warning to read, in one or two sentences.",
    "ja": "警告のどこを読めばよいかを 1〜2 文で。"
  },
  "detector": "<detector>",
  "expected": "finding"
}
```

| 項目 | 内容 |
| --- | --- |
| `id` | 一意な名前。進み具合の記録に使うので、公開後は変えない |
| `chapter` | `basics`、`high`、`medium`、`low`、`informational`、`optimization` のいずれか。同じ章の手順はこの順にまとめて並べる |
| `title` | 画面上部に出る見出し（`en` と `ja`） |
| `instruction` | 課題の説明（`en` と `ja`） |
| `target` | 解析するファイル。作業場所はこのファイルのディレクトリになる |
| `solc` | 自動で使う solc の版。ファイルの pragma と合わせる |
| `sample` | 見本のコマンド。入門の章のチュートリアルで表示する。それ以外は `null` |
| `explanation` | 「読み方」欄に出る、出力の読み方（`en` と `ja`） |
| `detector` | クリア判定に使う detector |
| `expected` | `finding`（1 件以上）か `clean`（0 件） |

### 5. 確かめる

全課題が想定どおりにクリアできるかを確かめます。

```sh
./lab check
```

すべての行に `✔` が付けば成功です。
最後に課題と `slither --list-detectors` の一覧も突き合わせ、課題のない detector や、Slither の一覧にない detector を使う課題があれば失敗にします。
最後に `./lab --lang en` と `./lab --lang ja` を開き、追加した課題を実際に解いてみてください。
コード欄で警告の行に印が付くこと、説明がどちらの言語でも画面に収まることも確かめます。

## 腕試しの問題を追加する

腕試しの問題は、複数の不具合を仕込んだヒントのないコントラクト 1 つで、`catalog.json` の 2 手順になります。
見つける手順では警告を出す detector を答え、直す手順ではコピーを書き換えてその警告をなくします。

```text
challenges/<level>-<n>/
├── README.md       英語。状況、進め方、ヒントを書き、答えは書かない
├── README.ja.md    日本語
└── <Name>.sol
challenges/solutions/<level>-<n>/<Name>.sol   模範解答。警告ごとに解説のコメントを付ける
```

- 仕込む不具合は、課題のある detector で見つかるものにする。どの警告も課題で教えた直し方で直せるようにするため
- `slither <Name>.sol` を実行し、問題の影響度の警告が仕込んだものとちょうど一致することを確かめる。下の影響度の警告は残ってもよいが、問題より上の影響度の警告は出さない
- 模範解答ではコントラクトの関数をすべて残し、コードを消さずに直す

2 つの手順は `target`、`solc`、`sample`、`impact` が共通で、次の項目を足します。

| 項目 | 内容 |
| --- | --- |
| `chapter` | `challenge` |
| `detector` | `null` |
| `impact` | 問題が扱う影響度。`["High"]` など。最終問題は `["High", "Medium", "Low"]` |
| `expected` | 見つける手順は `answer`、直す手順は `fix` |
| `answer` | 見つける手順で、対象に警告を出す `impact` の detector を名前順に並べたもの |
| `keep` | 直す手順で、修正後も残すべき関数 |
| `solution` | 直す手順で、模範解答のパス |

トップの README 2 つにある腕試しの表に、問題の行を足してください。答えの detector は載せません。
`./lab check` はコントラクトを Slither で解析し、警告を `answer` と突き合わせます。模範解答も解析し、直す手順をクリアできることと `keep` の関数が残っていることを確かめます。

## 新しい Slither に上げる

1. 新しい版の `slither-analyzer` を入れ、`.github/workflows/ci.yml`、上の表、README の版を上げる
2. `./lab check` を実行する
3. クリアできなくなった手順を直し、「課題のない detector」に出た detector の課題を足し、「slither --list-detectors にない detector」に出た detector の名前を直す
4. README の detector の数を直し、新しい課題を章の表に足す

## コードを変更する

プルリクエストの前に、次の 3 つを通してください。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

画面に出す文は、`t!("English", "日本語")` の形で両方の言語を書きます。
`format!` を使う文は `t!(format!(..), format!(..))` と書きます。

主なファイルの役割は次のとおりです。

| ファイル | 役割 |
| --- | --- |
| `src/main.rs` | 画面の状態、キー操作、組み込みコマンド |
| `src/ui.rs` | 画面の描画 |
| `src/shell.rs` | プロンプトの行編集と Tab 補完 |
| `src/scan.rs` | Slither と solc の実行 |
| `src/grade.rs` | クリアの判定 |
| `src/output.rs` | 出力の色、折り返し、表の組み直し |
| `src/code.rs` | Solidity の色付けと、警告が指す行 |
| `src/docs.rs` | `help <detector>` の説明 |
| `src/check.rs` | `./lab check` |
| `src/i18n.rs` | 表示の言語の選択と `t!` |

## プルリクエスト

- 1 つのプルリクエストでは 1 つのことを変える
- 何を変えたか、どう確かめたかを書く
- 画面が変わる場合は、スクリーンショットがあると助かる

## ライセンス

貢献したコードや課題は、このリポジトリと同じ [GNU Affero General Public License v3.0](LICENSE)（AGPL-3.0-only）で公開されます。
Slither と同じライセンスです。
