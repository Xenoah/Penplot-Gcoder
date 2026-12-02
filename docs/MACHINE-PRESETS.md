# 機種プリセットと原点からの Z / Machine presets and absolute Z

Studio の **Edit → Printer & preset settings → MACHINE PROFILE → Load a machine preset…** から選択します。選び直すと実測値は初期値に戻るため、調整後は JSON またはプロジェクトに保存してください。図面とレイヤーを作り直す必要はありません。

| 機種 | 公称造形範囲 (X × Y × Z) | Penplot-Gcoder |
| --- | --- | --- |
| EasyThreed K9 | このアプリの初期設定は 100 × 100 × 10 mm | 従来と同じ。[K9 ガイド](K9.md)を参照。 |
| Bambu Lab P1S | XY 256 × 256 mm / 新規プリセットZ上限250 mm | 未校正はレイアウト・実寸SVG。校正と動作確認後は[専用 .gcode.3mf を生成](P1S-PEN.ja.md)。|
| Voxelab Aries | 200 × 200 × 200 mm | **試験的 .gcode 出力**。実測した Z を設定してから出力。実機・純正ファームウェアでの実行は未検証。 |

造形範囲はペン付きの安全な作業範囲ではありません。原点の位置・方向、治具やケーブル、ベッドの固定具などを確認し、実用範囲を設定してください。P1S と Aries の 0 mm / 0 mm は「Z 未設定」であって、指令値ではありません。

## v0.21.0 のペン経路と機械指令

| プリセット | 原点・単位と作業範囲 | 用紙・機械への受け渡し |
| --- | --- | --- |
| EasyThreed K9 | 初期値は左手前、100 × 100 mm、絶対mm。ペン先とホルダーを基準にXY補正、接触Z、上昇量を測定。 | 手動HOME後、生成した `PLOT.GCODE` を本体で使用実績のあるSDカードへ。AT32の終了処理で起きるモーター解放はファイル外なので表示は「不明」。[K9ガイド](K9.md) |
| Voxelab Aries | 新規冷間プロファイルは中央原点、200 × 200 mm、絶対mm。Z増加でペン先が紙から離れる取り付けで、接触・退避の両方を実測。 | USBメモリに `.gcode` を保存し、本体側で選択する想定です。元のVoxelMakerファイルと出力形式を照合しました。実機での冷間受理は未確認です。[Ariesガイド](ARIES-PEN.ja.md) |
| Bambu Lab P1S | 新規設定は左手前、256 × 256 mm、Z上限250 mm。左手前18 × 28 mmの除外領域とXY補正を検査。 | **レイアウト経路を確認 → ペンCAM用に実寸SVGを保存**。公開CAMで校正・機種固有ジョブ作成へ進めます。v0.21.0の受け渡し手順です。v0.22.0の直接出力は[P1Sガイド](P1S-PEN.ja.md)を参照してください。 |

### P1Sで線画を引き渡す

1. EditでP1Sを選択し、配置して **レイアウト経路を確認**。点、閉じ線、既知の空走も除外領域や補正後の範囲を検査します。
2. **ペンCAM用に実寸SVGを保存**。表示中のレイヤーから生成した描画線と色を、用紙全体の実寸・紙上XYで保存します。ペン上げの移動、枠、機械補正は描画線に入りません。保存後のステータスとSVGの `desc` に描画範囲の幅・高さと中心XYが入ります。
3. 外部CAMが図柄を中央へ置き直す場合、**W・H・中心CX／CY**を指定し、回転0°で元の位置に合わせます。純粋な縦線では参照CAMのサイズ入力には高さを使います。外部CAMが生成する空走、装着位置、終了退避もそのCAMで確認してください。
4. [P1S Pen Plotterの公開実装](https://github.com/gtls64/p1s-pen-plotter/tree/086a4d56dc0a8af6294d29b299c900401b80a59d)には、1台のP1Sと専用ホルダーで試した作例があります。ペンを外して原点復帰し、停止中に治具でペン位置を合わせ、専用の `.gcode.3mf` をBambu Studioで開く方式です。ホルダーの前方突出、XYずれ、ペン長と紙を押す量、退避量は取り付け依存です。公開実装の開始処理には原点復帰中のファームウェア側加温の可能性も記されています。ユーザー機での冷間原点復帰・中断再開・取り付け後の全動作には確認が必要です。

CLIでも同じ検査済みの図面を出せます。

```text
penplot profile-init p1s.json --p1s
penplot layout-svg --profile p1s.json --fit 70 -o alignment-layout.svg examples/alignment-card.svg
penplot layout-svg -o saved-layout.svg drawing.penplot
```

同梱カードの16経路・2色を参照CAMで読み込み、幅116 mm、高さ69.6 mm、中心(128,128)で全頂点が元の紙上位置と一致することを確認しました。参照CAMでメモリ内に作成した試験アーカイブのプレートG-codeと、そのCAMの生成文字列もバイト単位で一致しました。この試験はv0.21.0の外部CAM受け渡し検証です。v0.22.0のBambu Studioでの検証範囲は[P1Sガイド](P1S-PEN.ja.md)に記載しています。

通常造形ジョブの加熱、押出、AMS、ワイプをペン動作に流用していません。P1Sの造形・補助・チャンバーファンは別の機能です。レイアウト画面には「機械指令なし」と表示します。[Bambu Studio公式設定](https://github.com/bambulab/BambuStudio/tree/master/resources/profiles/BBL/machine)

## 描画 Z と退避 Z

- **Draw Z（描画 Z）** / JSON の `pen_down_z`: ペン先が紙に軽く触れる位置。単位は mm、基準は原点復帰後の機械が使う絶対座標の Z=0。
- **Clearance Z（退避 Z）** / `pen_up_z`: 紙面・固定具と干渉しない移動高さ。**同じ Z=0 からの絶対位置**であり、描画 Z からの持ち上げ量ではありません。Z が大きいほど紙面から離れる構成のみ対応。
- **Common Z offset（共通 Z 補正）** / `offset_z`: 両方に加算されます。すでに実際の指令値を入力するなら 0 mm のままにしてください。たとえば設定上の描画 Z=2.0 mm、退避 Z=6.0 mm、補正=+0.5 mm なら、指令は Z2.500 と Z6.500（差は 4.0 mm）。数字は計算例であり機種の推奨値ではありません。
- 0.001 mm への丸め後も退避は描画より高く、両方とも 0〜Maximum Z の範囲内に設定します。**最初の退避 Z への移動が安全とは保証しません**。

## Voxelab Aries

v0.18.0の新規プリセットは中心XY原点とFlashPrint形式の冷間ペンジョブを使用します。描画Zと退避Zは実測して設定してください。開始原点復帰と終了退避はそれぞれ既定で無効です。旧保存設定の原点・出力形式は自動変更しません。手順と機種固有命令、プレビューの対象外となる動作は[Aries操作ガイド](ARIES-PEN.ja.md)を参照してください。

## Bambu Lab P1S

v0.20.0では提供されたBambu Studio 02.07.01.57のP1Sジョブを解析し、`printable_area`の256 mm角と`printable_height = 250`を新規プリセットへ反映しました。`bed_exclude_area`は左手前X=0〜18 / Y=0〜28 mmです。Editに橙色で表示し、描画線・閉じる線・既知の空走が境界を含めて通過するとレイアウト確認を停止します。XY補正にも追従します。保存済みのベッド寸法・Z上限・速度・校正値は書き換えません。

添付は通常の樹脂造形ジョブで、開始・終了にはヒーター、押出、AMS交換、ノズル清掃、ベッド外への移動が含まれます。これらをペン用の開始・終了コードには移植していません。`M203 X500 Y500 Z20`、Travel 500 mm/sは造形側の上限・設定値であり、ペン付きの実測速度ではありません。新規ペンプリセットはTravel 20・上昇2・下降1・Print 15 mm/s（100 / 100 / 50 / 75%）を維持します。添付ファイル本体・形状・個人情報はリポジトリや配布ZIPに含めません。

[Bambu Lab 公式クイックスタート](https://cdn1.bambulab.com/documentation/quick-start-59b0cefdc0fc4/P1S/English%20version-Quick%20Start%20Guide%20for%20P1S.pdf) の 256 mm 角は公称値です。[公式 Bambu Studio 機種設定](https://github.com/bambulab/BambuStudio/blob/master/resources/profiles/BBL/machine/Bambu%20Lab%20P1S%200.4%20nozzle.json) には除外領域があり、[通常の開始テンプレート](https://github.com/bambulab/BambuStudio/blob/master/resources/profiles/BBL/machine/Bambu%20Lab%20P1S%200.4%20nozzle%20template%20machine_start_gcode.json) はノズル・ベッド加熱、ホーミング、清掃、押出を含みます。そのテンプレートは取り込みません。v0.22.0ではペン・ホルダーを外した状態で原点復帰する専用ジョブを生成します。実測と機体ごとの確認事項は[P1Sガイド](P1S-PEN.ja.md)に記載しています。単なる拡張子変更での実行や制限の回避は行わないでください。

## CLI

```text
penplot profile-init p1s.json --p1s
penplot profile-init aries.json --aries
penplot check --profile p1s.json example.svg
penplot check --profile aries.json example.svg
```

`profile-init` は出発点となる JSON を生成します。未校正の P1S、および Z が未設定の Aries での `check` は XY のレイアウト確認のみ。Aries の `convert` には実測設定、`--calibrated`、出力先が必要です。P1Sの直接出力には専用の実測設定、機体ごとの動作確認、`--calibrated`、拡張子 `.gcode.3mf` が必要です。

---

Both height fields are absolute millimetres from the same active/homed Z=0. Keep the common offset at zero if you enter final commanded heights. P1S supports sliced pen plates after holder calibration and setup verification; Aries is experimental and starts with unmeasured Z; the K9 preset is unchanged. The app writes files only and never connects to a printer. Aries files may include explicit optional homing/parking; no heating or extrusion is emitted.

## v0.20.0 新規プリセットの速度比率

Travel 100%・上昇100%・下降50%・Print 75%。XYはTravel、Zは上昇のmm/sを100%とします。K9は40 / 2 / 1 / 30 mm/s、P1SとAriesは20 / 2 / 1 / 15 mm/sです。最高速度の指定ではなく、従来のTravel・上昇の初期値を基準にしています。旧プロジェクト・保存済みプロファイルの速度は変更しません。各速度欄のmm/sは追加の倍率をかけず、生成時にmm/minへ変換します。
