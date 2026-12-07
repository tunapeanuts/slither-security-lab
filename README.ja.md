# Slither Security Lab

[English](README.md) | 日本語

![Slither Security Lab のオープニング画面。SLITHER と SECURITY LAB のロゴが左から順に現れ、進み具合と slither のバージョンが表示される](docs/images/opening.ja.gif)

Slither のコマンドを自分で入力し、出力を読むためのターミナル教材。
Ratatui で、課題の説明、コード、シェルと同じ感覚で使えるターミナルを一つの画面に並べる。
全22手順のうち、最初の4手順がチュートリアルで、その後はコマンドの見本がない課題になる。
10 個の detector について、脆弱なコントラクトと修正版を解析して比べる。

| 課題 | detector | 影響度 | 内容 |
| --- | --- | --- | --- |
| 01 | `tx-origin` | Medium | `tx.origin` で権限を確かめる |
| 02 | `unchecked-lowlevel` | Medium | 低水準 `call` の戻り値を捨てる |
| 03 | `reentrancy-eth` | High | 送金の後に残高を更新する |
| 04 | `controlled-delegatecall` | High | 呼び出し元が `delegatecall` の先を選べる |
| 05 | `arbitrary-send-eth` | High | 呼び出し元が送金先を選べる |
| 06 | `suicidal` | High | 誰でも `selfdestruct` できる |
| 07 | `unchecked-transfer` | High | トークン送金の戻り値を捨てる |
| 08 | `weak-prng` | High | `block.timestamp` で抽選する |
| 09 | `incorrect-equality` | Medium | 残高を `==` で比べる |
| 10 | `locked-ether` | Medium | 受け取った Ether を引き出せない |

全課題をクリアすると達成画面が開く。後から `trophy` で開き直せる。

## 準備

Rust 1.88 以降、Python 3.10 以降、Slither 0.11 以降、`solc-select` が必要。

```sh
python3 -m pip install --user -U slither-analyzer solc-select
solc-select install 0.8.20
slither --version
```

`slither` が見つからない場合は `~/.local/bin` を `PATH` に加える。
古い Slither では detector の名前が違い、課題をクリアできないことがある。オープニングに警告が出たら、上の `-U` 付きのコマンドで更新する。
`solc-select use` で全体のコンパイラを切り替える必要はない。

## 起動

```sh
git clone https://github.com/tunapeanuts/slither-security-lab.git
cd slither-security-lab
./lab
```

初回は Cargo が TUI をビルドする。
起動するとオープニングに進み具合と `slither --version` の確認結果が出る。Enter で前回の続きから始まる。
60 列 × 16 行以上のターミナルで使う。100 列以上あると、コードとターミナルが左右に並ぶ。

表示の言語は環境変数 `LANG`（`LC_ALL`、`LC_MESSAGES` が設定されていればそちら）に従い、`ja` で始まれば日本語、それ以外は英語になる。
`LANG` に関係なく日本語で使うには `--lang ja` を付ける。

```sh
./lab --lang ja
```

![課題 7「再入可能性を調べる」を解いている画面。左に vulnerable.sol のコードと警告が指す行、右に slither vulnerable.sol --detect reentrancy-eth の出力とクリアの表示が並ぶ](docs/images/lab.ja.png)

画面の上から順に、課題の見出しと進み具合、課題の説明とクリア条件、コードとターミナル、ステータスバーが並ぶ。
ターミナルは普段のシェルと同じように使う。`$` の後にコマンドを打って Enter で実行すると、出力が下に流れ、終わると次の `$` が出る。
作業場所は表示中の課題のディレクトリなので、`slither vulnerable.sol --detect tx-origin` のようにファイル名だけで指定できる。
Solidity コンパイラのバージョンも課題ごとに自動で設定され、ターミナルの枠の右上に表示される。
Slither の出力は色付きのまま表示し、`--list-detectors` の表は画面幅に合わせて組み直す。

脆弱な例は指定 detector の警告1件以上、修正版は警告0件でクリアになる。
対象ファイルと detector も確認するため、別のファイルの解析結果ではクリアにならない。
クリアすると `✔ クリア` と出るので、`next` で次の課題へ進む。
「tx-origin って何？」と思ったら `help tx-origin` と打つ。説明、攻撃シナリオのコード、対策、Wiki の URL が出る。
説明はインストール済みの Slither が持つ文書（`slither --list-detectors-json`）から読むので、オフラインでも使え、Slither の版とも一致する。
警告が指す行は左のコードに印が付く。`●` が問題の文、`│` がその関数の範囲を示す。
クリア記録は `.slither-lab-state.json` に保存され、再起動時には最初の未クリア課題から再開する。

### コマンド

| コマンド | 操作 |
| --- | --- |
| `slither …` / `solc …` | 実行する。`SOLC_VERSION=… slither …` で別のコンパイラも試せる |
| `next` / `prev` | 次 / 前の課題へ |
| `steps` / `step N` | 課題の一覧 / N 番目の課題へ |
| `ls` / `cat FILE` | ファイルの一覧 / 中身を表示 |
| `less [FILE]` | コードを全画面で読む（`F2` でも開く） |
| `clear` | 表示を消す（`Ctrl+L`） |
| `trophy` | 全課題クリア後の達成画面を開く |
| `help` | コマンドとキーの一覧 |
| `help DETECTOR` / `man DETECTOR` | detector の公式の説明（Slither の Wiki と同じ文面）。名前の一部でも探せる |
| `exit` | 終了（空の行で `Ctrl+D`） |

### キー

プロンプトのキーは bash などの readline に合わせている。

| キー | 操作 |
| --- | --- |
| `Tab` | コマンド、ファイル名、`--` オプション、`--detect` や `help` の後の detector 名を補完。候補が複数なら一覧を出す |
| `↑` / `↓`、`Ctrl+P` / `Ctrl+N` | 履歴 |
| `←` / `→`、`Ctrl+B` / `Ctrl+F` | カーソル移動 |
| `Ctrl+←` / `Ctrl+→`、`Alt+B` / `Alt+F` | 単語単位で移動 |
| `Home` / `End`、`Ctrl+A` / `Ctrl+E` | 行頭 / 行末 |
| `Ctrl+U` / `Ctrl+K` / `Ctrl+W` | カーソルより前を消す / 後ろを消す / 直前の単語を消す |
| `Ctrl+C` | 入力中の行を取り消す。実行中ならコマンドを止める |
| `Ctrl+D` | 空の行なら終了 |
| `Ctrl+L` | 表示を消す |
| `PageUp` / `PageDown`、`Shift+↑` / `Shift+↓`、ホイール | 出力をさかのぼる。文字を打つと最下行へ戻る |
| `F2` | コードを全画面で読む |

`Esc` では終了しない。
マウスのホイールを使うため、文字を選んでコピーするときは `Shift` を押しながらドラッグする。
VS Code の統合ターミナルでは `F1` や `Ctrl+P` を VS Code 自身が受け取るため、`help` と `↑` を使う。

全画面のコード表示は less と同じキーで動く。

| キー | 操作 |
| --- | --- |
| `j` / `k`、`↑` / `↓` | 1 行移動 |
| `Space` / `b`、`PageDown` / `PageUp` | 1 ページ移動 |
| `g` / `G` | 先頭 / 末尾 |
| `h` / `l`、`←` / `→` | 横に移動 |
| `n` / `N` | 警告が指す次 / 前の行へ |
| `Tab` | `vulnerable.sol` と `fixed.sol` を切り替え |
| `q`、`Esc`、`F2` | 戻る |

外部のコマンドとして実行できるのは `slither` と `solc` だけで、パイプとリダイレクトは扱わない。
180 秒たっても終わらないコマンドは自動で止まる。
Slither は警告を検出したときにも終了コード `1` を返すことがあるので、本文の警告と件数を読む。

TUI を使わず通常のシェルで課題を試す場合は、最初に `export SOLC_VERSION=0.8.20` を一度実行する。

## 貢献

新しい課題、説明の改善、不具合の報告を歓迎しています。
課題の足し方、確かめ方、プルリクエストの流れは [CONTRIBUTING.ja.md](CONTRIBUTING.ja.md) にまとめてある。
参加するときは [行動規範](CODE_OF_CONDUCT.ja.md) を守ってほしい。
課題を追加・変更したら、全課題が想定どおりにクリアできるかを次のコマンドで確かめる。

```sh
./lab check
```

## ライセンス

Copyright (C) 2026 Slither Security Lab contributors

[GNU Affero General Public License v3.0](LICENSE)（AGPL-3.0-only）。
解析に使う [Slither](https://github.com/crytic/slither) と同じライセンスにしている。
このプログラムはフリーソフトウェアで、AGPLv3 の条件のもとで再配布と改変ができる。
有用であることを願って配布するが、無保証である。詳しくは [LICENSE](LICENSE) を読むこと。
