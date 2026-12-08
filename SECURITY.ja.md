# セキュリティポリシー

[English](SECURITY.md) | 日本語

## 課題のコントラクトはわざと脆弱にしてある

`lessons/` の `vulnerable.sol` は、Slither に見つけさせるために欠陥を入れてあります。`fixed.sol` も、その課題が扱う問題しか直していないことがあります。
どれも教材なので、脆弱性として報告しないでください。実際のコントラクトにデプロイしたり、写したりもしないでください。
修正版がまだ危険など、課題の内容が間違っているときは、普通の issue で知らせてください。

## Lab 自体の脆弱性を報告する

Lab 自体の問題は、公開せずに報告してください。たとえば次のようなものです。

- `slither` と `solc` 以外のプログラムやシェルを Lab が実行してしまう
- 課題や `catalog.json` の書き方で、Lab にリポジトリの外のファイルを読み書きさせられる
- Lab に表示された出力で、Lab を終えたあともターミナルを操作できてしまう

[GitHub の非公開の脆弱性報告](https://github.com/tunapeanuts/slither-security-lab/security/advisories/new)を使ってください。
使えないときは **[tun4pe4nuts@gmail.com](mailto:tun4pe4nuts@gmail.com)** にメールしてください。
修正が出るまでは、公開の issue にしないでください。
英語でも日本語でもかまいません。

版（`git describe --tags`）、再現の手順、攻撃者が何をできるようになるかを書いてください。
1 週間以内の返信を目指します。

Slither、solc、solc-select の問題は、それぞれのプロジェクトに報告してください：[Slither](https://github.com/crytic/slither/security)、[Solidity](https://github.com/ethereum/solidity/security/policy)、[solc-select](https://github.com/crytic/solc-select)。

## 修正の対象になる版

修正するのは最新のリリースだけです。
