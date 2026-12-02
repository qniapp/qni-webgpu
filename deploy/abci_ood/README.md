# QNI WebGPU ABCI Open OnDemand アプリ

このディレクトリは、ABCI の Open OnDemand Sandbox Apps に配置する Batch Connect アプリ定義。
`qni-webgpu` の Web UI と Qiskit GPU バックエンドを Singularity / Apptainer イメージとして GPU ノード上で起動する。

## 配置

```bash
mkdir -p "$HOME/ondemand/dev/qni-webgpu"
rsync -a --delete deploy/abci_ood/ "$HOME/ondemand/dev/qni-webgpu/"
```

Open OnDemand の "My Sandbox Apps" から QNI WebGPU を選び、以下を入力する。

- `Singularity / Apptainer Image Path`: `$HOME/qni-webgpu.sif` のような絶対パス
- `ABCI Resource Type`: 利用する GPU 資源種別
- `ABCI Group`: ABCI グループ名
- `Authentication`: 既定は `OOD forwarded user (ABCI-Q)`。認証なし、ユーザー名 / パスワード生成、既存 `.htpasswd` も選択できる。

## ABCI-Q のユーザー認証

既定の `forwarded_user` モードは、Singularity / Apptainer に
`QNI_REQUIRE_FORWARDED_USER=true` を渡す。nginx はすべての要求で
`X-Forwarded-User` を起動時の `id -un` と大文字・小文字を区別して照合し、
不一致またはヘッダーなしなら 403 を返す。`/health`、`/run`、静的ファイル、
`/node/<host>/<port>/` 配下も対象となる。

OOD 4.1 以降では `Authorization` がアプリへ転送されないため、ABCI-Q では
このモードを使う。既存の Basic 認証モードの処理は変更していないが、この OOD 経路では動作しない。
他のモードでは転送ユーザー検査を明示的に無効にし、通常の Docker 実行でも既定は無効。
ローカル開発と GitHub Pages には影響しない。
コンテナで両方式を設定した場合は両方を要求するが、OOD のフォームでは併用しない。
ただし `/health` と `/node/.../health` は転送ユーザー検査のみを行い、
Basic 認証単独の場合は従来どおり公開する。

この方式は OOD が認証済みユーザー名でヘッダーを上書きすることを前提とする。
アプリのポートは信頼できる OOD プロキシからのみ接続できるよう制限する。
直接接続できる相手はヘッダーを偽装できるため、単独の公開サーバー向け認証としては使わない。

## 実行時の制約

- 本番ランナーは `qiskit-gpu` のみ。
- `mock` と `qiskit-cpu-dev` は Open OnDemand 実行時に許可しない。
- Web UI は `/node/<host>/<port>/` 配下から静的ファイルを読み、API は同じ接続元の `/run` へ送る。
