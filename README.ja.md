# Slither Security Lab

[English](README.md) | 日本語

[![CI](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml) [![Latest release](https://img.shields.io/github/v/release/tunapeanuts/slither-security-lab)](https://github.com/tunapeanuts/slither-security-lab/releases/latest)

<p align="center">
  <img src="docs/images/opening.ja.gif" width="720" alt="Slither Security Lab のオープニング画面。SLITHER と SECURITY LAB のロゴが左から順に現れ、章ごとの進み具合と slither のバージョンが表示される">
</p>

Slither のコマンドを自分で入力し、出力を読むためのターミナル教材。
Ratatui で、課題の説明、コード、シェルと同じ感覚で使えるターミナルを一つの画面に並べる。
課題は章に分かれている。
入門の章で教材の使い方と警告の読み方を学び、その後は影響度ごとに High から Optimization までの章が続く。
各課題では、脆弱なコントラクトと修正版を解析して結果を比べる。
Slither 0.11.6 の `slither --list-detectors` に載る 101 個の detector のうち 100 個を、202 手順で扱う。

章の名前を開くと、扱う detector の一覧が出る。

<details>
<summary><b>入門 · 22 手順 · detector 10 個</b></summary>

最初の 4 手順は Lab の使い方のチュートリアル。続く 10 課題では、影響度の違う detector を 1 つずつ扱う。

| 課題 | detector | 影響度 | 内容 |
| --- | --- | --- | --- |
| 1 | [`tx-origin`](lessons/tx-origin/) | Medium | `tx.origin` で権限を確かめる |
| 2 | [`unchecked-lowlevel`](lessons/unchecked-lowlevel/) | Medium | 低水準 `call` の戻り値を捨てる |
| 3 | [`reentrancy-eth`](lessons/reentrancy-eth/) | High | 送金の後に残高を更新する |
| 4 | [`controlled-delegatecall`](lessons/controlled-delegatecall/) | High | 呼び出し元が `delegatecall` の先を選べる |
| 5 | [`arbitrary-send-eth`](lessons/arbitrary-send-eth/) | High | 呼び出し元が送金先を選べる |
| 6 | [`suicidal`](lessons/suicidal/) | High | 誰でも `selfdestruct` できる |
| 7 | [`unchecked-transfer`](lessons/unchecked-transfer/) | High | トークン送金の戻り値を捨てる |
| 8 | [`weak-prng`](lessons/weak-prng/) | High | `block.timestamp` で抽選する |
| 9 | [`incorrect-equality`](lessons/incorrect-equality/) | Medium | 残高を `==` で比べる |
| 10 | [`locked-ether`](lessons/locked-ether/) | Medium | 受け取った Ether を引き出せない |

</details>

<details>
<summary><b>High · 46 手順 · detector 23 個</b></summary>

Slither が影響度 High とする detector のうち、入門で扱わなかったもの。

| detector | 課題 |
| --- | --- |
| [`arbitrary-send-erc20`](lessons/arbitrary-send-erc20/) | 他人のトークンを引き出せる |
| [`arbitrary-send-erc20-permit`](lessons/arbitrary-send-erc20-permit/) | permit を信じすぎる |
| [`msg-value-loop`](lessons/msg-value-loop/) | msg.value を何度も数える |
| [`delegatecall-loop`](lessons/delegatecall-loop/) | multicall で msg.value を使い回す |
| [`msg-value-in-nonpayable`](lessons/msg-value-in-nonpayable/) | 誰も払えない参加費 |
| [`reentrancy-balance`](lessons/reentrancy-balance/) | 一度払って二度買う |
| [`unprotected-upgrade`](lessons/unprotected-upgrade/) | 誰でも乗っ取れる実装コントラクト |
| [`protected-vars`](lessons/protected-vars/) | 書き込める人を Slither に伝える |
| [`uninitialized-state`](lessons/uninitialized-state/) | 設定されない送金先 |
| [`array-by-reference`](lessons/array-by-reference/) | コピーを消している |
| [`encode-packed-collision`](lessons/encode-packed-collision/) | 二つの名前、同じハッシュ |
| [`incorrect-exp`](lessons/incorrect-exp/) | ^ はべき乗ではない |
| [`incorrect-shift`](lessons/incorrect-shift/) | シフトの引数が逆 |
| [`incorrect-return`](lessons/incorrect-return/) | すべてを終わらせる return |
| [`return-leave`](lessons/return-leave/) | 二つの値の返し方を間違える |
| [`rtlo`](lessons/rtlo/) | 逆向きに見えるコード |
| [`shadowing-state`](lessons/shadowing-state/) | 二人の owner |
| [`controlled-array-length`](lessons/controlled-array-length/) | 配列の長さを自由に決める |
| [`uninitialized-storage`](lessons/uninitialized-storage/) | スロット 0 を指すポインタ |
| [`public-mappings-nested`](lessons/public-mappings-nested/) | 信用できない getter |
| [`multiple-constructors`](lessons/multiple-constructors/) | 二つのコンストラクタ |
| [`storage-array`](lessons/storage-array/) | 負の数で起きるコンパイラのバグ |
| [`abiencoderv2-array`](lessons/abiencoderv2-array/) | 入れ子の配列を誤ってエンコードする |

</details>

<details>
<summary><b>Medium · 48 手順 · detector 24 個</b></summary>

Slither が影響度 Medium とする detector のうち、入門で扱わなかったもの。

| detector | 課題 |
| --- | --- |
| [`reentrancy-no-eth`](lessons/reentrancy-no-eth/) | Ether を使わない再入 |
| [`unchecked-send`](lessons/unchecked-send/) | 消えるかもしれない返金 |
| [`unused-return`](lessons/unused-return/) | 結果を見ていない |
| [`uninitialized-local`](lessons/uninitialized-local/) | 0 のままの変数 |
| [`divide-before-multiply`](lessons/divide-before-multiply/) | 割るのが早すぎる |
| [`tautology`](lessons/tautology/) | いつも通るチェック |
| [`tautological-compare`](lessons/tautological-compare/) | 自分自身と比べる |
| [`boolean-cst`](lessons/boolean-cst/) | \|\| true |
| [`write-after-write`](lessons/write-after-write/) | 同じ変数に二度書く |
| [`mapping-deletion`](lessons/mapping-deletion/) | delete しても mapping は空にならない |
| [`erc20-interface`](lessons/erc20-interface/) | 何も返さない transfer |
| [`erc721-interface`](lessons/erc721-interface/) | ERC-20 に見える NFT |
| [`domain-separator-collision`](lessons/domain-separator-collision/) | DOMAIN_SEPARATOR を隠す名前 |
| [`out-of-order-retryable`](lessons/out-of-order-retryable/) | L2 への二通の伝言 |
| [`gelato-unprotected-randomness`](lessons/gelato-unprotected-randomness/) | 何度でも引き直せる抽選 |
| [`chronicle-unchecked-price`](lessons/chronicle-unchecked-price/) | オラクルを無条件に信じる |
| [`pyth-deprecated-functions`](lessons/pyth-deprecated-functions/) | 非推奨の Pyth 関数 |
| [`pyth-unchecked-confidence`](lessons/pyth-unchecked-confidence/) | 価格の確かさを見ない |
| [`pyth-unchecked-publishtime`](lessons/pyth-unchecked-publishtime/) | ずっと前の価格 |
| [`shadowing-abstract`](lessons/shadowing-abstract/) | 二人の admin |
| [`constant-function-state`](lessons/constant-function-state/) | 書き込む view |
| [`constant-function-asm`](lessons/constant-function-asm/) | view の中のアセンブリ |
| [`reused-constructor`](lessons/reused-constructor/) | 二度渡した引数 |
| [`enum-conversion`](lessons/enum-conversion/) | 存在しない enum の値 |

</details>

<details>
<summary><b>Low · 34 手順 · detector 17 個</b></summary>

| detector | 課題 |
| --- | --- |
| [`missing-zero-check`](lessons/missing-zero-check/) | 誰でもない相手に金庫を渡す |
| [`events-access`](lessons/events-access/) | 黙って変わる owner |
| [`events-maths`](lessons/events-maths/) | 黙って変わる手数料 |
| [`timestamp`](lessons/timestamp/) | 30 秒の窓 |
| [`calls-loop`](lessons/calls-loop/) | 一人の失敗で全員が止まる |
| [`reentrancy-benign`](lessons/reentrancy-benign/) | 遅れて更新されるカウンタ |
| [`reentrancy-events`](lessons/reentrancy-events/) | 順番の狂うイベント |
| [`return-bomb`](lessons/return-bomb/) | 返ってくるデータが多すぎる |
| [`shadowing-local`](lessons/shadowing-local/) | owner = owner |
| [`shadowing-builtin`](lessons/shadowing-builtin/) | 止めない require |
| [`incorrect-modifier`](lessons/incorrect-modifier/) | 黙って飛ばす修飾子 |
| [`void-cst`](lessons/void-cst/) | 存在しないコンストラクタを呼ぶ |
| [`chainlink-feed-registry`](lessons/chainlink-feed-registry/) | メインネットにしかないレジストリ |
| [`optimism-deprecation`](lessons/optimism-deprecation/) | 引退した Optimism のコントラクト |
| [`incorrect-unary`](lessons/incorrect-unary/) | += のつもりの =+ |
| [`variable-scope`](lessons/variable-scope/) | ブロックの外で使われる変数 |
| [`uninitialized-fptr-cst`](lessons/uninitialized-fptr-cst/) | 早すぎる関数ポインタの呼び出し |

</details>

<details>
<summary><b>Informational · 42 手順 · detector 21 個</b></summary>

| detector | 課題 |
| --- | --- |
| [`reentrancy-unlimited-gas`](lessons/reentrancy-unlimited-gas/) | 2300 ガスのおかげで安全なだけ |
| [`dead-code`](lessons/dead-code/) | 誰も呼ばないチェック |
| [`unused-state`](lessons/unused-state/) | 何も制限しない上限 |
| [`redundant-statements`](lessons/redundant-statements/) | deadline; |
| [`boolean-equal`](lessons/boolean-equal/) | == false |
| [`too-many-digits`](lessons/too-many-digits/) | ゼロを数える |
| [`unindexed-event-address`](lessons/unindexed-event-address/) | 検索できないイベント |
| [`erc20-indexed`](lessons/erc20-indexed/) | indexed のない Transfer |
| [`naming-convention`](lessons/naming-convention/) | Mint か mint か |
| [`costly-loop`](lessons/costly-loop/) | ループの中で何度も保存する |
| [`function-init-state`](lessons/function-init-state/) | 早すぎる手数料の計算 |
| [`assert-state-change`](lessons/assert-state-change/) | 数を数える assert |
| [`low-level-calls`](lessons/low-level-calls/) | トークンを手で呼ぶ |
| [`assembly`](lessons/assembly/) | 要らないアセンブリ |
| [`missing-inheritance`](lessons/missing-inheritance/) | 実装しているのに宣言しない |
| [`unimplemented-functions`](lessons/unimplemented-functions/) | エラーを消すための abstract |
| [`incorrect-using-for`](lessons/incorrect-using-for/) | 何も結びつけない using |
| [`cyclomatic-complexity`](lessons/cyclomatic-complexity/) | 分かれ道が多すぎる |
| [`solc-version`](lessons/solc-version/) | 既知のバグを持つコンパイラ |
| [`pragma`](lessons/pragma/) | 二つのファイル、二つの版 |
| [`deprecated-standards`](lessons/deprecated-standards/) | throw と suicide |

</details>

<details>
<summary><b>Optimization · 10 手順 · detector 5 個</b></summary>

| detector | 課題 |
| --- | --- |
| [`constable-states`](lessons/constable-states/) | 変わらない価格 |
| [`immutable-states`](lessons/immutable-states/) | 一度だけ設定する owner |
| [`cache-array-length`](lessons/cache-array-length/) | 一周ごとに length を読む |
| [`external-function`](lessons/external-function/) | external で済むのに public |
| [`var-read-using-this`](lessons/var-read-using-this/) | 変数を読むために自分を呼ぶ |

</details>

`name-reused` は扱わない。Slither はこれを Truffle のプロジェクトでしか実行せず、Truffle は開発が終了している。

章をクリアするとその章の達成画面が、全課題をクリアすると全体の達成画面が開く。後から `trophy` で開き直せる。

## 準備

Rust 1.88 以降、Python 3.10 以降、Slither 0.11 以降、`solc-select` が必要。

```sh
python3 -m pip install --user -U slither-analyzer solc-select
solc-select install 0.8.20 0.8.24 0.5.17 0.5.9 0.4.26 0.4.22 0.4.4
slither --version
```

`slither` が見つからない場合は `~/.local/bin` を `PATH` に加える。
古い Slither では detector の名前が違い、課題をクリアできないことがある。オープニングに警告が出たら、上の `-U` 付きのコマンドで更新する。
ほとんどの課題は solc 0.8.20 を使う。ほかの版は、特定のコンパイラに関わる課題のためのもの。古い版のバグ、新しい版では通らない書き方、版のチェックそのものを扱う。
`solc-select use` で全体のコンパイラを切り替える必要はない。

## 起動

```sh
git clone https://github.com/tunapeanuts/slither-security-lab.git
cd slither-security-lab
./lab
```

`main` には未リリースの変更も入る。リリースごとの変更は [Releases](https://github.com/tunapeanuts/slither-security-lab/releases) と [CHANGELOG.ja.md](CHANGELOG.ja.md) にまとめてある。

初回は Cargo が TUI をビルドする。
起動するとオープニングに進み具合と `slither --version` の確認結果が出る。Enter で前回の続きから始まる。
60 列 × 16 行以上のターミナルで使う。100 列以上あると、コードとターミナルが左右に並ぶ。

表示の言語は環境変数 `LANG`（`LC_ALL`、`LC_MESSAGES` が設定されていればそちら）に従い、`ja` で始まれば日本語、それ以外は英語になる。
`LANG` に関係なく日本語で使うには `--lang ja` を付ける。

```sh
./lab --lang ja
```

![入門の章の課題 7「再入可能性を調べる」を解いている画面。左に vulnerable.sol のコードと警告が指す行、右に slither vulnerable.sol --detect reentrancy-eth の出力とクリアの表示が並ぶ](docs/images/lab.ja.png)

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
| `steps` / `step N` | この章の課題の一覧 / 章の N 番目の課題へ |
| `chapter [NAME]` | 章の一覧 / 章を移る（`basics`、`high` など） |
| `ls` / `cat FILE` | ファイルの一覧 / 中身を表示 |
| `less [FILE]` | コードを全画面で読む（`F2` でも開く） |
| `clear` | 表示を消す（`Ctrl+L`） |
| `trophy [NAME]` | クリアした章や全課題クリアの達成画面を開く |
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

TUI を使わず通常のシェルで課題を試す場合は、各課題の README に従う。コンパイラの版とコマンドが書いてある。

## 貢献

新しい課題、説明の改善、不具合の報告を歓迎しています。
課題の足し方、確かめ方、プルリクエストの流れは [CONTRIBUTING.ja.md](CONTRIBUTING.ja.md) にまとめてある。
参加するときは [行動規範](docs/ja/CODE_OF_CONDUCT.md) を守ってほしい。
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
