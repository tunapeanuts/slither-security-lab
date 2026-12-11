# Slither Security Lab

[English](README.md) | 日本語

[![CI](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml) [![Latest release](https://img.shields.io/github/v/release/tunapeanuts/slither-security-lab)](https://github.com/tunapeanuts/slither-security-lab/releases/latest)

**ハンズオンで Slither を学びましょう！**

Slither Security Lab は、スマートコントラクトの静的解析ツール [Slither](https://github.com/crytic/slither) をターミナルで手を動かしながら学べる教材です。
自分でコマンドを打って警告を読み、脆弱なコントラクトと直したコントラクトを見比べます。
課題を進めるうちにそれぞれの detector が何を見つけ、なぜそれが危ないのかが分かってきます。

<p align="center">
  <img src="docs/images/opening.ja.gif" width="720" alt="Slither Security Lab のオープニング画面。SLITHER と SECURITY LAB のロゴが左から順に現れ、章ごとの進み具合と slither のバージョンが表示される">
</p>

画面は Ratatui で作った 1 枚だけです。課題の説明とコードを見ながら、いつものシェルと同じ感覚でコマンドを打てます。
まずは入門の章で教材の使い方と警告の読み方を覚えましょう。
その先には High から Optimization まで影響度ごとの章が待っています。
全 202 手順で Slither 0.11.6 の detector 101 個のうち 100 個に出会えます。
最後は腕試しの章で力を試しましょう。ヒントのないコントラクトから問題を見つけ、自分の手で直します。
章をクリアするとお祝いの画面が出ます。全章の制覇を目指してみてください。

章の名前を開くと扱う detector の一覧が出ます。

<details>
<summary><b>入門 · 22 手順 · detector 10 個</b></summary>

最初の 4 手順は Lab の使い方のチュートリアルです。続く 10 課題では影響度の違う detector を 1 つずつ扱います。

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

Slither が影響度 High とする detector のうち入門で扱わなかったものです。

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

Slither が影響度 Medium とする detector のうち入門で扱わなかったものです。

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

<details>
<summary><b>腕試し · 14 手順 · 7 問</b></summary>

どの問題にも複数の不具合が仕込まれていて、どの detector で見つかるかは示しません。
まず問題の影響度の警告を出す detector をすべて答えます。次に自分用のコピーを直し、その警告を 0 件にします。

| 問題 | コントラクト | 影響度 | 内容 |
| --- | --- | --- | --- |
| High 1 | [`Crowdfund.sol`](challenges/high-1/) | High | 作成者が受け取るか支援者が取り戻す支援金 |
| High 2 | [`Raffle.sol`](challenges/high-2/) | High | 当選者が賞金を総取りするくじ |
| Medium 1 | [`Payroll.sol`](challenges/medium-1/) | Medium | 働いた日数分の給料 |
| Medium 2 | [`Market.sol`](challenges/medium-2/) | Medium | 手数料を取る招待制のマーケット |
| Low 1 | [`Treasury.sol`](challenges/low-1/) | Low | 手数料率と受取人を決める管理者 |
| Low 2 | [`Airdrop.sol`](challenges/low-2/) | Low | 登録者全員に同じ量を配るトークン |
| 最終問題 | [`Vault.sol`](challenges/final/) | High、Medium、Low | keeper が運用するトークンの金庫 |

ここでは答えの detector をあえて載せていません。
解説付きの模範解答は [challenges/solutions](challenges/solutions/) にあり、直す手順をクリアすると Lab の中でも `solution` で開けます。
High、Medium、Low の章をクリアすると、その影響度の問題に案内されます。

</details>

`name-reused` は扱いません。Slither はこれを Truffle のプロジェクトでしか実行せず、その Truffle は開発が終了しているためです。

章をクリアするとその章の達成画面が開き、全課題をクリアすると全体の達成画面が開きます。どちらも後から `trophy` で開き直せます。

## 準備

Rust 1.88 以降、Python 3.10 以降、Slither 0.11 以降と `solc-select` が必要です。

```sh
python3 -m pip install --user -U slither-analyzer solc-select
solc-select install 0.8.20 0.8.24 0.5.17 0.5.9 0.4.26 0.4.22 0.4.4
slither --version
```

`slither` が見つからないときは `~/.local/bin` を `PATH` に加えてください。
古い Slither では detector の名前が違うため課題をクリアできないことがあります。オープニングに警告が出たら上の `-U` 付きのコマンドで更新してください。
ほとんどの課題は solc 0.8.20 を使います。ほかの版は古い版のバグや新しい版では通らない書き方、版のチェックそのものを扱う課題のためのものです。
`solc-select use` で全体のコンパイラを切り替える必要はありません。

## 起動

```sh
git clone https://github.com/tunapeanuts/slither-security-lab.git
cd slither-security-lab
./lab
```

`main` には未リリースの変更も入ります。リリースごとの変更は [Releases](https://github.com/tunapeanuts/slither-security-lab/releases) と [CHANGELOG.ja.md](CHANGELOG.ja.md) にまとめてあります。

初回は Cargo が TUI をビルドします。
起動するとオープニングに進み具合と `slither --version` の確認結果が出ます。Enter を押すと前回の続きから始まります。
60 列 × 16 行以上のターミナルで使ってください。100 列以上あるとコードとターミナルが左右に並びます。

表示の言語は環境変数 `LANG` で決まります（`LC_ALL` か `LC_MESSAGES` が設定されていればそちらが優先です）。`ja` で始まれば日本語で、それ以外なら英語です。
`LANG` に関係なく日本語で使うには `--lang ja` を付けます。

```sh
./lab --lang ja
```

![入門の章の課題 7「再入可能性を調べる」を解いている画面。左に vulnerable.sol のコードと警告が指す行、右に slither vulnerable.sol --detect reentrancy-eth の出力とクリアの表示が並ぶ](docs/images/lab.ja.png)

画面には上から順に課題の見出しと進み具合、課題の説明とクリア条件、コードとターミナル、ステータスバーが並びます。
ターミナルは普段のシェルと同じように使えます。`$` の後にコマンドを打って Enter を押すと出力が下に流れ、終わると次の `$` が出ます。
作業場所は表示中の課題のディレクトリなので、`slither vulnerable.sol --detect tx-origin` のようにファイル名だけで指定できます。
Solidity コンパイラのバージョンも課題ごとに自動で設定され、ターミナルの枠の右上に表示されます。
Slither の出力は色付きのまま表示し、`--list-detectors` の表は画面幅に合わせて組み直します。

脆弱な例は指定した detector の警告が 1 件以上、修正版は警告が 0 件でクリアになります。
対象のファイルと detector も確かめるので、別のファイルを解析してもクリアにはなりません。
クリアすると `✔ クリア` と出るので `next` で次の課題へ進みます。
「tx-origin って何？」と思ったら `help tx-origin` と打ってください。説明、攻撃シナリオのコード、対策、Wiki の URL が出ます。
説明はインストール済みの Slither が持つ文書（`slither --list-detectors-json`）から読みます。そのためオフラインでも使え、内容は手元の Slither の版と一致します。
警告が指す行には左のコードに印が付きます。`●` は問題の文、`│` はその関数の範囲です。
クリア記録は `.slither-lab-state.json` に保存され、再起動すると最初の未クリア課題から再開します。

### コマンド

| コマンド | 操作 |
| --- | --- |
| `slither …` / `solc …` | 実行する（`SOLC_VERSION=… slither …` で別のコンパイラも試せる） |
| `next` / `prev` | 次 / 前の課題へ |
| `steps [NAME]` | この章（または別の章）の課題の一覧 |
| `step [NAME] N` | この章（または別の章）の N 番目の課題へ（`step challenge 3` など） |
| `chapter [NAME]` | 章の一覧 / 章を移る（`basics`、`high` など） |
| `ls` / `cat FILE` | ファイルの一覧 / 中身を表示 |
| `less [FILE]` | コードを全画面で読む（`F2` でも開く） |
| `clear` | 表示を消す（`Ctrl+L`） |
| `trophy [NAME]` | クリアした章や全課題クリアの達成画面を開く |
| `help` | コマンドとキーの一覧 |
| `help DETECTOR` / `man DETECTOR` | detector の公式の説明（Slither の Wiki と同じ文面。名前の一部でも探せる） |
| `exit` | 終了（空の行で `Ctrl+D`） |

腕試しの章では次のコマンドも使えます。

| コマンド | 操作 |
| --- | --- |
| `answer NAME…` | 警告を出す detector を答える（見つける手順） |
| `edit` | 自分用のコピーを `$VISUAL` か `$EDITOR` で開く（直す手順） |
| `diff` | 変えたところを表示する |
| `reset --yes` | コピーを最初の状態に戻す |
| `solution` | 直す手順をクリアした後で模範解答を開く（Tab で自分のコピーと切り替え） |

![腕試しの High 1「問題を見つける」の画面。左に Crowdfund.sol のコードと Slither が指す行、右に slither Crowdfund.sol の出力と answer reentrancy-eth tx-origin への判定が並ぶ。tx-origin の影響度は High ではなく Medium で、High の detector があと 2 個あると示されている](docs/images/challenge.ja.png)

直す手順で書き換えるのは `.slither-lab-work/` にあるコピーです。git の管理外なので元のファイルは変わりません。
別のウィンドウのエディタでコピーを直しても構いません。ファイルが変わるとコードの表示も読み直されます。

### キー

プロンプトのキーは bash などの readline に合わせています。

| キー | 操作 |
| --- | --- |
| `Tab` | コマンド、ファイル名、`--` オプション、`--detect` や `help` の後の detector 名を補完（候補が複数なら一覧を出す） |
| `↑` / `↓`、`Ctrl+P` / `Ctrl+N` | 履歴 |
| `←` / `→`、`Ctrl+B` / `Ctrl+F` | カーソル移動 |
| `Ctrl+←` / `Ctrl+→`、`Alt+B` / `Alt+F` | 単語単位で移動 |
| `Home` / `End`、`Ctrl+A` / `Ctrl+E` | 行頭 / 行末 |
| `Ctrl+U` / `Ctrl+K` / `Ctrl+W` | カーソルより前を消す / 後ろを消す / 直前の単語を消す |
| `Ctrl+C` | 入力中の行を取り消す（実行中ならコマンドを止める） |
| `Ctrl+D` | 空の行なら終了 |
| `Ctrl+L` | 表示を消す |
| `PageUp` / `PageDown`、`Shift+↑` / `Shift+↓`、ホイール | 出力をさかのぼる（文字を打つと最下行へ戻る） |
| `F2` | コードを全画面で読む |

`Esc` では終了しません。
マウスのホイールを使うので、文字を選んでコピーするときは `Shift` を押しながらドラッグしてください。
VS Code の統合ターミナルでは `F1` や `Ctrl+P` を VS Code 自身が受け取ってしまうので、代わりに `help` と `↑` を使ってください。

全画面のコード表示は less と同じキーで動きます。

| キー | 操作 |
| --- | --- |
| `j` / `k`、`↑` / `↓` | 1 行移動 |
| `Space` / `b`、`PageDown` / `PageUp` | 1 ページ移動 |
| `g` / `G` | 先頭 / 末尾 |
| `h` / `l`、`←` / `→` | 横に移動 |
| `n` / `N` | 警告が指す次 / 前の行へ |
| `Tab` | `vulnerable.sol` と `fixed.sol` を切り替え |
| `q`、`Esc`、`F2` | 戻る |

外部のコマンドとして実行できるのは `slither` と `solc` だけで、パイプとリダイレクトは使えません。
180 秒たっても終わらないコマンドは自動で止まります。
Slither は警告を見つけたときにも終了コード `1` を返すことがあります。成否は終了コードではなく出力の警告と件数で判断してください。

TUI を使わずに普通のシェルで課題を試すときは各課題の README を見てください。コンパイラの版とコマンドが書いてあります。

## 貢献

新しい課題、説明の改善、不具合の報告を歓迎しています。
課題の足し方と確かめ方、プルリクエストの流れは [CONTRIBUTING.ja.md](CONTRIBUTING.ja.md) にまとめてあります。
参加するときは [行動規範](docs/ja/CODE_OF_CONDUCT.md) を守ってください。
課題を足したり変えたりしたときは、全課題が想定どおりにクリアできるかを次のコマンドで確かめてください。

```sh
./lab check
```

## ライセンス

Copyright (C) 2026 Slither Security Lab contributors

ライセンスは [GNU Affero General Public License v3.0](LICENSE)（AGPL-3.0-only）です。
解析に使う [Slither](https://github.com/crytic/slither) と同じライセンスにしています。
このプログラムはフリーソフトウェアで、AGPLv3 の条件のもとで再配布と改変ができます。
有用であることを願って配布していますが、無保証です。詳しくは [LICENSE](LICENSE) を読んでください。
