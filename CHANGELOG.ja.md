# 変更履歴

[English](CHANGELOG.md) | 日本語

## 未リリース

- 腕試しの章を追加。High、Medium、Low の各 2 問と 3 つの影響度が混ざった最終問題の計 7 問（14 手順）。どの問題もヒントのないコントラクトで、警告を出す detector を `answer` で答えた後に自分用のコピーを直して警告をなくす
- 直す手順では `.slither-lab-work/` のコピーを書き換える。`edit`、`diff`、`reset --yes`、クリア後の `solution` が使える
- `step 章の名前 N` で別の章の課題へ移れる。`steps 章の名前` の一覧にもそのコマンドが出る
- High、Medium、Low の章をクリアすると、その影響度の腕試しに案内される

## 1.0.0 - 2026-12-08

最初のリリース。
Slither 0.11.6 の `slither --list-detectors` に載る 101 個の detector のうち 100 個を、202 手順で扱う。

| 章 | 手順 | detector |
| --- | --- | --- |
| 入門 | 22 | 10 個。最初の 4 手順はチュートリアル |
| High | 46 | 23 個 |
| Medium | 48 | 24 個 |
| Low | 34 | 17 個 |
| Informational | 42 | 21 個 |
| Optimization | 10 | 5 個 |

`name-reused` は扱わない。Slither が Truffle のプロジェクトでしか実行しないため。

- 課題、コード、シェルと同じように使えるターミナルを 1 画面にまとめた
- detector と対象ファイルで判定する。脆弱版は警告 1 件以上、修正版は 0 件でクリア
- 警告が指す行をコード欄に印で示す
- `help DETECTOR` で、インストール済みの Slither に入っている説明を読める
- 章をクリアするとその章の画面、全手順をクリアすると ALL CLEAR の画面が開く。`trophy` でまた開ける
- 英語と日本語。`LANG` か `--lang` で選ぶ
- `./lab check` で全手順を確かめ、Slither の一覧に課題のない detector があれば失敗にする
- セキュリティポリシー（SECURITY.ja.md）と、対応する最も古い Rust 1.88 でも試す CI
