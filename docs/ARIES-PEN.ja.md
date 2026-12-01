# Voxelab Ariesをペンプロッタにする（v0.18.0）

提供されたVoxelMaker／FlashPrint系G-codeを機種形式の参考にした**試験的な対応**です。提供ファイルのモデル形状や印刷経路は配布物に含めません。3Dプリントの180層を紙へ重ね描きする変換でもありません。Penplot-Gcoderで編集した線画・文字・塗りを、Aries向けの新しいファイルにします。

## 設定と出力

1. **Edit → 右上のPrinter / preset settings… → Load a machine preset… → Voxelab Aries** を選びます。新規プリセットは200×200 mm・中心XY原点・FlashPrint形式です。
2. 取り付けたペンと紙で、原点復帰後の **Draw Z**（接触位置）と **Clearance Z**（紙・固定具から離れる位置）を実測して設定します。両方とも同じ機械原点からの絶対mmです。0／0のままでは生成・出力できません。元の印刷ファイルにあるZ0.2やZ0.4をペンの接触位置として流用しないでください。
3. **FlashPrint形式の冷間ペンジョブ** が有効であることを確認します。紙の左下を(0,0)とするEdit配置は従来どおり。200 mmベッドなら紙の中央(100,100)が機械のX0 Y0です。ペンとノズルの位置差はCommand offset X/Yへ設定します。
4. **開始時に原点復帰する** は既定で無効です。無効時は本体側でHOMEと保存済みオフセットの適用を済ませてから実行します。有効時は `G28 → M132 → 指定Z → G161 XY` を出力します。**XY原点復帰前のZ** は初期値50 mmですが、接触Zとは別です。取り付け部を含む原点復帰経路を確認し、Clearance Z以上・Maximum Z以下に設定してください。
5. **終了時にZ・XYを退避する** も既定で無効です。有効時だけ `G162 Z → G28 XY → M132` を出力します。無効時は最後の位置でペンを上げて終了します。モーターを解除するM18は出力しません。
6. 最初は小さな図形を中央へ置き、ペンを外した **Air run** で確認します。**G-codeを生成 → G-code Preview → G-codeを書き出す…** の順に進み、`.gcode` を保存します。本体へ自動送信はしません。
7. 本体側でファイル認識、冷間の開始・終了、座標方向と退避を確認してから、Air runを外して描画用ファイルを再生成します。添付された印刷用ファイルをそのままペン付きで実行するものではありません。

## 出力する内容

- サンプルに見られる `M603 MINX… MAXX… MINY… MAXY… Z… T0` を、実際の丸め済み描画・空走座標から生成します。曲線化した空走も含みます。この命令の範囲宣言としての扱いは提供サンプルからの推定で、メーカーによる冷間ペン動作の保証ではありません。
- `M104 S0 T0`、`M140 S0 T0` でヒーター目標を0へ設定。`M107`、`G90`、`M108 T0` と、分離したG1のXY／Z移動を使用します。
- 加熱設定、M6/M7などの温度待ち、E軸押出、パージ、元の各層、G91、M18、用途が未確認のM651/M652は転記しません。AriesではG21やG4待機も新規形式に出力しません。
- 色別ファイルでも紙座標と原点は固定です。各色のM603範囲は変わっても、絵の位置は変わりません。

## プレビューの範囲

描画部分のG-codeから2D／3D、タイムライン、現在行と前後行を表示します。開始・終了の機種コードは全文一覧／出力ファイルには残しますが、**原点復帰・保存オフセット適用・開始位置不明の移動・終了退避の動作と所要時間はシミュレートしません**。ファームウェア内部の動作・干渉・加減速も未検証です。

## 旧プロジェクトとCLI

旧Aries設定は読み込み時に原点や出力形式を変更しません。Editで冷間ジョブを有効化すると中心原点へ切り替わるので、配置と実測値を確認してから再生成してください。K9とP1Sの既存動作は変わりません。

```text
penplot profile-init aries.json --aries
penplot check --profile aries.json --fit 95 examples/alignment-card.svg
```

JSONで実測した `pen_down_z` / `pen_up_z` / 必要な補正を設定した後:

```text
penplot convert --profile aries.json --calibrated --air-run --fit 95 -o aries-airrun.gcode examples/alignment-card.svg
```

`aries_job.home_before_run` / `aries_job.park_after_run` が開始／終了の機種動作、`aries_job.home_clearance_z` がXY原点復帰前のZです。同梱 `examples/aries-pen-profile.json` は未校正なので、そのままでは出力できません。

## 根拠と未確認部分

Ariesの公称200 mm範囲と`.gx / .g / .gcode`は[メーカーの説明書](https://enfss.voxelab3dp.com/10000/software/704d44cbccfc0bc0ab8dfa2747925e31.pdf)を参照しています。[Flashforge公式Curaガイド](https://en.fss.flashforge.com/10000/software/59578ec5bff6b5671194cde932f0e99f.pdf)にも同系統の中心原点・原点復帰シーケンスがありますが、こちらは別機種Adventurer 3向けの補助資料です。Ariesの根拠は提供された実ファイルとAries説明書であり、別機種の150 mm設定は使いません。

実機での冷間ファイル受け付け、原点復帰とペン取り付け部の干渉、実測Z、実ジェスチャーと今回のネイティブGUIは未確認です。公開時のCI・テスト結果はReleaseに記載します。
