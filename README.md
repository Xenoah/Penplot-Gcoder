# Penplot-Gcoder

SVG・DXF・画像を読み込み、文字や手描きを加え、3D プリンター用のペン描画経路を編集・検査して `.GCODE` に保存するオフラインの Rust デスクトップアプリ。Windows 向け GUI と、GUI なしで同じファイルを生成できる CLI がある。**Python・クラウド・プリンターへの接続は不要**。

## v0.22.0　P1S用 .gcode.3mf を直接保存

校正したP1Sで **G-CODE生成 → プレビュー → P1S用 .gcode.3mf を保存** と進むと、確認したG-codeをスライス済みプレートに書き出せます。着脱式ホルダーと10 mmゲージを使い、装着前の原点復帰、装着・取り外しの手動停止を含みます。外形・接触Zの実測と機体ごとの動作確認が必要です。未校正時は実寸SVGを利用できます。

[P1Sの校正・操作ガイド](docs/P1S-PEN.ja.md) · [変更内容と検証範囲](docs/releases/v0.22.0.md)

以下はクラウドLinuxで撮影したv0.22.0の実UIです。同梱の文字図面とソフトウェア検証用の校正値を使用しています。

![P1Sの指令経路と追従するG-code行](docs/screenshots/studio-v0.22.0-linux-p1s-route.png)

![取り外し位置での手動停止指令](docs/screenshots/studio-v0.22.0-linux-p1s-removal.png)

## v0.21.0　G-code行ごとの機械状態とP1S用の実寸SVG

**G-codeプレビュー**でコード行をクリックすると、その行で一時停止します。ペンの上げ下げ、ファン、ヒーターの目標、モーター、絶対座標モードを再生位置に合わせて確認できます。P1Sはレイアウト確認後、紙上の位置と色を保持したSVGを外部ペンCAMへ渡せます。

[操作ガイド](docs/WORKSPACE.ja.md) · [機種別の出力・校正手順](docs/MACHINE-PRESETS.md) · [変更内容](docs/releases/v0.21.0.md) · [公開版のダウンロード](https://github.com/Xenoah/Penplot-Gcoder/releases/latest)

クラウドLinuxの実UIです。Ariesの描画中はペン目標「下げ」、ファンと両ヒーターは「OFF」、明示指令のないモーターは「不明」と表示されます。

![v0.21.0 Ariesの再生位置と機械指令](docs/screenshots/studio-v0.21.0-linux-draw.png)

![v0.21.0 P1Sの経路確認と実寸SVG保存](docs/screenshots/studio-v0.21.0-linux-p1s.png)

## v0.20.0: Editへの取り込み統合と速度反映

ImportをEditへ統合。画像プレビューはホイールで拡大、ドラッグで移動できます。変更後は **G-CODE生成** が点滅し、生成 → プレビュー → Exportへ進みます。レイアウト確認も設定速度で再生します。新規プリセットはTravel 100%・上昇100%・下降50%・Print 75%です。P1Sの提供G-codeからXY範囲・Z上限250 mm・左手前18×28 mmの除外領域を反映し、描画・空走の通過を検出します。

[操作ガイド](docs/WORKSPACE.ja.md) | [Release notes](docs/releases/v0.20.0.md)

以下は **v0.20.0のLinux実アプリ** の画面です。P1Sの実機出力は引き続き未対応、Ariesは描画Z・退避Zの実測が必要です。保存済みの速度・校正値は変更しません。

![v0.20.0 Linux Edit内の取り込み・ホイールズーム](docs/screenshots/studio-v0.20.0-linux-import.png)

![v0.20.0 Linux G-code Preview](docs/screenshots/studio-v0.20.0-linux-preview.png)

![v0.20.0 Linux P1Sの範囲と除外領域](docs/screenshots/studio-v0.20.0-linux-p1s.png)

[実画面と確認記録](docs/screenshots/v0.20.0-capture.md)

## v0.19.0: ネオンのサイバーパンクUI

深いネイビーにシアンとマゼンタの光、角張ったパネル、グリッド背景を組み合わせた新しい操作画面です。選択中のタブと主ボタンを強調し、G-code再生では発光するペン位置と現在行を追えます。上部の **演出 / Motion FX** で装飾アニメーションを切り替えられます。

[Windows x64 ZIP v0.19.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.19.0/Penplot-Gcoder-v0.19.0-Windows-x64.zip) | [操作ガイド](docs/WORKSPACE.ja.md) | [Release notes](docs/releases/v0.19.0.md)

以下は **v0.19.0のLinux実アプリ** を直接撮影した画面です。紙面とインク色は保持し、Generate → Preview → Export、機械設定、保存形式、生成G-codeは従来どおりです。WindowsのネイティブGUIと実機運転は未検証です。

![v0.19.0 Linux Edit: ネオンの操作画面](docs/screenshots/studio-v0.19.0-linux-edit.png)

![v0.19.0 Linux G-code Preview: ペン位置・現在行・タイムライン](docs/screenshots/studio-v0.19.0-linux-preview.png)

[実画面の撮影・操作確認記録](docs/screenshots/v0.19.0-capture.md)

## v0.18.1: AirRunを廃止、通常描画に統一

AirRunの切り替え、専用G-code、空走専用の時間表示を削除しました。**Generate → Preview → Export** で、常に設定した描画Zを使うファイルを生成します。色別出力も同じです。旧CLIの `--air-run` は廃止のエラーで停止し、ファイルを作りません。保存済みの図形・機械設定は保持し、再読込後はGenerateから始めます。

[Windows x64 ZIP v0.18.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.18.1/Penplot-Gcoder-v0.18.1-Windows-x64.zip) | [操作ガイド](docs/WORKSPACE.ja.md) | [Aries操作ガイド](docs/ARIES-PEN.ja.md) | [Release notes](docs/releases/v0.18.1.md)

新版のネイティブ画面は未撮影です。下は **v0.17.10のLinux実画面（旧版・参考）** で、現在のUIとはAirRun表示が異なります。実機運転は未検証です。

![旧版参考: v0.17.10 Linux G-code Preview](docs/screenshots/studio-v0.17.10-linux-2d.png)

## v0.18.0: Voxelab Ariesの冷間ペンジョブ

VoxelMaker／FlashPrint系の提供サンプルをもとに、中心XY原点とペン用の開始・終了処理を追加しました。加熱・押出・温度待ちは出力せず、ペンの描画Zと退避Zを使います。開始原点復帰と終了退避は個別設定で、既定は無効です。旧プロジェクトの出力形式は保持します。

[Windows x64 ZIP v0.18.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.18.0/Penplot-Gcoder-v0.18.0-Windows-x64.zip) | [Aries操作ガイド](docs/ARIES-PEN.ja.md) | [未校正プロファイル](examples/aries-pen-profile.json) | [Release notes](docs/releases/v0.18.0.md)

**実測したペン高さの設定が必要です。Aries実機での冷間実行は未検証です。** この版の実画面は未撮影です。今回のクラウド環境ではデスクトップ操作機能を利用できず、GUI内部の生成→確認→出力とCLIをテストしています。以下は画面構成の参考となる **v0.17.10のLinux実画面** です。

![参考: v0.17.10 Linux G-code Preview](docs/screenshots/studio-v0.17.10-linux-2d.png)

## v0.17.10: Rust 1.97互換と配布ガイドの整備

描画幅23箇所のf32型を明示し、文字経路処理のループを新しいClippyでも警告なしにしました。配布用Rustは1.90を維持し、CIにRust 1.97の検査を追加しました。ZIPには現在版を含む全リリースノートとレビュー用SVGを同梱し、READMEからオフラインでも参照できます。

[Windows x64 ZIP v0.17.10](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.10/Penplot-Gcoder-v0.17.10-Windows-x64.zip) | [Review status](docs/REVIEW-v0.16.0.ja.md) | [Release notes](docs/releases/v0.17.10.md) | [Guide](docs/WORKSPACE.ja.md)

以下は **v0.17.10のLinux実画面** です。公開サンプルを使い、アプリのウィンドウを直接撮影しました。2D／3Dとも現在行1439と前後のG-codeを表示し、3Dでは紙面を基準にしたペンの上下を確認できます。

![v0.17.10 Linux 2D: 現在行と前後のG-code](docs/screenshots/studio-v0.17.10-linux-2d.png)

![v0.17.10 Linux 3D: 紙面上の文字とペン上げ](docs/screenshots/studio-v0.17.10-linux-3d.png)

![v0.17.10 Linux P1S: G-codeを出力しないレイアウト経路確認](docs/screenshots/studio-v0.17.10-linux-layout.png)

Rust 1.90／1.97の双方で178テストとClippyを確認。Windows実GUIではGenerate→Preview→Export、再生時のコード追従、Export後の表示保持を確認しました。[撮影・確認記録](docs/screenshots/v0.17.10-capture.md)。実機運転は未検証です。

## v0.17.9: G-code読み取りの前提を明確化

非ASCIIのパラメータでパニックする問題を修正し、片軸だけの絶対G1移動、行内コメント、G4 Sによる秒指定の待機に対応しました。未対応の命令・座標モード・不正な数値がある場合は、途中までの不正確な再生を取り消し、該当行を表示します。

[Windows x64 ZIP v0.17.9](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.9/Penplot-Gcoder-v0.17.9-Windows-x64.zip) | [Release notes](docs/releases/v0.17.9.md) | [Guide](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.8: プレビュー操作の日本語表示

日本語切り替えに、再生・一時停止・先頭／末尾・動作凡例・表示リセット・ズーム案内・ペン上げ・コード一覧・追従再開を接続しました。生成／出力とレイアウト経路プレビューの主要操作・説明も日本語で表示します。切り替えても再生位置は変わりません。

[Windows x64 ZIP v0.17.8](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.8/Penplot-Gcoder-v0.17.8-Windows-x64.zip) | [Release notes](docs/releases/v0.17.8.md) | [Guide](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.7: 低フレームレートでも実時間で再生

1フレームの経過時間を0.1秒で打ち切る処理を廃止し、低フレームレートでも設定した倍率で再生します。一時停止中は進めず、負の時間や非有限値は無視します。

[Windows x64 ZIP v0.17.7](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.7/Penplot-Gcoder-v0.17.7-Windows-x64.zip) | [Release notes](docs/releases/v0.17.7.md) | [Guide](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.6: Export後の表示状態を保持

確認中のG-codeを保存したときは、保存先だけを更新します。再生位置・再生速度・再生状態・ズーム・移動・2D／3D・Z倍率・ペン上げ表示・コード一覧と追従設定を保持します。新しくGenerateしたときは新しいスナップショットへ切り替えます。

[Windows x64 ZIP v0.17.6](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.6/Penplot-Gcoder-v0.17.6-Windows-x64.zip) | [Release notes](docs/releases/v0.17.6.md) | [Guide](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.5: スクロールとズームの操作を分離

Previewの通常ホイールはページのスクロールに使います。経路のズームはCtrl／Cmd＋ホイール、またはピンチで行い、カーソル位置を中心に拡大します。ドラッグ移動とReset viewは従来どおりです。

[Windows x64 ZIP v0.17.5](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.5/Penplot-Gcoder-v0.17.5-Windows-x64.zip) | [Release notes](docs/releases/v0.17.5.md) | [Guide](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.4: タイムラインの視認性と時間割合

Draw／Travel／Lift／Lower／Dwellを固定色で表示し、凡例と一致させました。黒やオレンジのインクでも動作を区別できます。各表示列に含まれる動作時間を合計して描画し、大きなファイルでも先頭命令だけで全体を塗る問題を解消しました。インク色は経路キャンバスに反映されます。

[Windows x64 ZIP v0.17.4](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.4/Penplot-Gcoder-v0.17.4-Windows-x64.zip) | [Release notes](docs/releases/v0.17.4.md) | [Guide](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.3: 大きな経路を欠けずに表示

24,000区間を超える経路でも区間を間引かず表示します。連続した同色・同種の移動をポリラインにまとめて保持し、ペン上げ・色変更・停止をまたいで線を接続しません。再生中は完了部分・未完了部分・現在位置を同じ全経路から描画します。

[Windows x64 ZIP v0.17.3](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.3/Penplot-Gcoder-v0.17.3-Windows-x64.zip) | [Release notes](docs/releases/v0.17.3.md) | [Guide](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.2：出力制限中の機種でも経路を確認

P1S／Z未設定のAriesでも **Preview layout route** で経路順とペン上げを確認できます。高さ・速度は模式表示で、G-codeの生成・出力制限は維持します。

[Windows x64 ZIP v0.17.2](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.2/Penplot-Gcoder-v0.17.2-Windows-x64.zip) · [変更内容](docs/releases/v0.17.2.md) · [操作ガイド](docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。基本表示の実画面は下のv0.17.1欄に掲載しています。

## v0.17.1：3Dの向きと紙面の高さを修正

3Dを紙の表側から見下ろす向きへ修正し、文字の鏡像を解消しました。紙面を実測Draw Zに合わせ、描画線が紙から浮く問題も修正しています。Zの表示倍率を変えても描画線は紙面上に残り、G-codeの座標・速度・内容は変わりません。

[Windows x64 ZIP v0.17.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.1/Penplot-Gcoder-v0.17.1-Windows-x64.zip) / [操作ガイド](docs/WORKSPACE.ja.md) / [変更内容と検証](docs/releases/v0.17.1.md)

以下はv0.17.1のLinux実画面です。同梱の文字サンプルから取り出した公開パスを使用しています。

![v0.17.1 Linux実画面：2Dの文字](docs/screenshots/studio-v0.17.1-linux-2d.png)

![v0.17.1 Linux実画面：紙の表側から見た3Dの文字](docs/screenshots/studio-v0.17.1-linux-3d.png)

## v0.17.0：再生に合わせて流れるG-code一覧

**Playすると、G-code一覧が現在の命令に合わせて自動スクロールします。** 行番号と色付きハイライトで前後の命令を確認できます。一覧を手動スクロールすると追従だけが外れ、**Resume follow** で再生位置へ戻れます。広い画面は経路の右、狭い画面は下に一覧を表示します。

[操作ガイド](docs/WORKSPACE.ja.md) / [変更内容と検証](docs/releases/v0.17.0.md)。[Windows x64 ZIP v0.17.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.0/Penplot-Gcoder-v0.17.0-Windows-x64.zip)。

以下は同梱の公開サンプルから取得したLinux実アプリの画面です。

![v0.17.0 Linux実画面：現在行に追従するG-code一覧](docs/screenshots/studio-v0.17.0-linux-live-code.png)

![v0.17.0 Linux実画面：3Dの移動とG-code現在行](docs/screenshots/studio-v0.17.0-linux-3d-code.png)

## v0.16.0：G-codeのズーム・タイムライン・3D再生

**G-code Preview上でホイールズーム、ドラッグ移動、Reset view。生成済みコマンドをPlayで再生し、秒数・色付きタイムラインで途中へ移動できます。** 2D / 3Dは同じ再生位置を共有し、現在の命令行・紙上XY・指令Z・F値を表示します。Editは2D編集専用になりました。

[Windows x64 ZIP v0.16.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.16.0/Penplot-Gcoder-v0.16.0-Windows-x64.zip) / [操作ガイド](docs/WORKSPACE.ja.md) / [変更内容と検証](docs/releases/v0.16.0.md)

XY移動・Z上下・G4待機を出力ファイルから読み取り、指定F値で補間します。初期位置が不明な最初のXY/Z移動、実機の加減速・ファームウェア制限・干渉は再現しません。再生やズームは表示だけの操作で、ExportするG-codeを変更しません。

Windowsの実GUIで2D/3Dの再生・ズーム・シーク・G-code保存を確認済みです。

### v0.16.0 の Linux 実画面

公開タグ `v0.16.0`（`bf6620a6b1de0d3b761c085a9c53c300717f7392`）をクラウドLinuxで実行し、同梱の `alignment-card.svg` を生成した画面です。**Windows版の画像ではありません。** 画像をクリックすると原寸で確認できます。

**2D：描画途中のタイムラインと再生操作（80.17秒で一時停止）。**

[![v0.16.0 Linux実画面：2Dタイムライン・再生操作・現在命令](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-2d.png)](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-2d.png)

**3D：ペンを上げた空移動（84.23秒、指令Z=5 mmで一時停止）。オレンジは空走、Z表示は3倍に誇張しています。**

[![v0.16.0 Linux実画面：3Dのペン上昇・空走とタイムライン](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-3d.png)](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-3d.png)

[撮影条件・画像ハッシュ](https://github.com/Xenoah/Penplot-Gcoder/blob/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/v0.16.0-linux-capture.md)

## 旧版 v0.15.0：次の操作が分かるUIフロー

上部の主ボタンが **Generate G-code → Export G-code** と進みます。生成済みでEditへ戻ると **Review G-code**、変更後は **Regenerate G-code**。取り込み完了後はEditへ戻り、右側は **Layers / Slice settings** を切り替えて使います。右上の機種・プリセットから設定へ直接移動できます。生成プレビューは確認領域を広げ、画像取り込みのAdd image / Cancelは常時表示にしました。

[Windows x64 ZIP v0.15.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.15.0/Penplot-Gcoder-v0.15.0-Windows-x64.zip) / [操作ガイド](docs/WORKSPACE.ja.md) / [変更内容と検証](docs/releases/v0.15.0.md)

![v0.15.0の実画面：Editのレイヤーと次の操作](docs/screenshots/studio-v0.15.0-edit.png)

![v0.15.0の実画面：大きな生成プレビューとExport](docs/screenshots/studio-v0.15.0-preview.png)

## v0.14.1：スライス設定はEdit、機種とプリセットは右上

**Edit** の右側に **SLICE SETTINGS** をまとめました。**Paths & fill** で連続文字・経路・ハッチ、**Image path filter** で短い画像経路の除外、**Printer & preset settings** で機械・Z高さ・速度を調整します。右上の **Printer / Preset** は全タブで現在の機種名・保存プロファイル名を表示します。

[Windows x64 ZIP v0.14.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.14.1/Penplot-Gcoder-v0.14.1-Windows-x64.zip) / [操作ガイド](docs/WORKSPACE.ja.md) / [変更内容と検証](docs/releases/v0.14.1.md)

**Editで設定 → Generate G-code → Preview → Export**。変更後は再生成してください。

![v0.14.1の実画面：Editのスライス設定と右上の機種・プリセット](docs/screenshots/studio-v0.14.1-edit.png)

![v0.14.1の実画面：生成済みG-codeを確認してExport](docs/screenshots/studio-v0.14.1-preview.png)

## v0.14.0：文字の接点でペンを上げずに続けて描く

**PATH PLANNING → Continuous text strokes** をオンにし、**Generate G-code → Preview → Export** と進めます。接続したパーツと輪を連続で描き、分岐の戻りは元の線上に限定します。濁点など離れた部分はペンを上げます。保存済み文字にも元フォントなしで適用できます。新規文書はオン、旧プロジェクトは従来動作を保持してオフで開きます。

[Windows x64 ZIP v0.14.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.14.0/Penplot-Gcoder-v0.14.0-Windows-x64.zip) / [文字の操作ガイド](docs/TEXT-WRITING.ja.md) / [変更内容・CAD/CAMの参考と検証](docs/releases/v0.14.0.md)

同梱例ではペン下げ **80回 → 27回**。同じ線を戻る部分は濃くなる場合があり、正確な手書きの筆順は保証しません。旧動作はオフで選べます。

### v0.14.0 の実画面

同じLinux実アプリ・同じ文書の生成結果です。オレンジはペン上げ中の移動です。

![連続描画オフ：80経路](docs/screenshots/studio-v0.14.0-before.png)

![連続描画オン：27経路](docs/screenshots/studio-v0.14.0-continuous.png)

## v0.13.1：フォント未検出でも文字編集を続ける

保存時の書体がない場合も、使える書体で **Preview paths → この書体で適用 / Apply replacement** と進めます。ファイルから読み込んだ書体はアプリ起動中の次の追加・再編集へ引き継ぎ、追加・適用ボタンは下部へ常時表示します。

[Windows x64 ZIP v0.13.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.13.1/Penplot-Gcoder-v0.13.1-Windows-x64.zip) / [文字の操作ガイド](docs/TEXT-WRITING.ja.md) / [修正内容と検証](docs/releases/v0.13.1.md)


## v0.13.1 の実画面

Linux の実アプリで、フォント未検出の状態から代替書体をプレビュー・適用し、さらに新規文字を追加して G-code を生成した画面です。

![警告表示中もプレビューと「この書体で適用」で編集を確定](docs/screenshots/studio-v0.13.1-font-recovery.png)

![新規文字を追加した2レイヤーと生成済みG-code](docs/screenshots/studio-v0.13.1-added-gcode.png)

## v0.13.0：フォントの元曲線から滑らかな一本線

OTF／TTF のベクトル輪郭から中心経路を計算し、文字の階段状のガタつきを改善しました。機械彫刻・一定線幅の書体に適しています。**Text… → Font file… → 一本線で書く → Preview paths → Add text → 1. Generate G-code → 2. Preview → 3. Export** の順で使います。[Windows x64 ZIP](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.13.0/Penplot-Gcoder-v0.13.0-Windows-x64.zip) / [文字の操作ガイド](docs/TEXT-WRITING.ja.md) / [変更内容](docs/releases/v0.13.0.md)

![v0.13.0 実画面：元フォントから生成した滑らかな一本線](docs/screenshots/studio-v0.13.0-text.png)

![v0.13.0 実画面：文字から生成した描画用 G-code](docs/screenshots/studio-v0.13.0-text-gcode.png)

[例の書体：f.k 機械彫刻](https://font.kim/) は別途取得してください。フォント本体は同梱しません。書体からの中心軸推定であり、筆順や実機彫刻精度の保証ではありません。既存の外枠・保存済み文字はそのまま開けます。新方式への更新は **Edit text… → Preview paths → Apply text** です。

## v0.12.0：ペン幅で省略・生成してから確認と保存

**ペン幅より細い部分の除外**を追加しました。画像取り込みでは **Ignore image details thinner than pen** をオンにしてペン幅を指定。塗りはペン幅を考慮して外周・穴から経路を離し、ペンが収まらない細い領域を省きます。

出力は **1. Generate G-code → 2. Preview → 3. Export** の順です。編集・機械設定を変更したら再生成が必要です。Exportはプレビュー中の生成済みコマンドをそのまま保存します。[使い方と制限](docs/PEN-WIDTH.ja.md) / [v0.12.0 変更内容](docs/releases/v0.12.0.md)

![v0.12.0の実画面：ペン幅を考慮した塗り](docs/screenshots/studio-v0.12.0-pen-width.png)

![v0.12.0の実画面：生成済みG-codeのプレビューとExport](docs/screenshots/studio-v0.12.0-gcode-preview.png)

## v0.11.0：バケツでパターン塗り

**Edit → バケツ塗り / Bucket fill** で領域をクリックし、**水玉・斜線・クロスハッチング**を割り当てられます。**密度**で濃淡を調整し、スライス前にグレースケールで仕上がりを確認。その同じパターンを実際のペン描画経路として出力します。穴・Undo/Redo・領域別再編集・保存に対応。[使い方と制限](docs/BUCKET-FILL.ja.md) / [v0.11.0 変更内容と実画面](docs/releases/v0.11.0.md)

## v0.10.0：線画抽出と色塗り

画像の取り込みに **Clean line art**（背景ムラ補正・点ノイズ除去・細線の中心線抽出）と **Color hatch**（最大2〜8色の独立レイヤーとハッチ塗り）を追加しました。従来の **Threshold (classic) → Outline / Centerline** もそのまま使えます。間隔・角度・白背景除外をプレビューで調整でき、透明な穴と色境界を保ちます。

**Export colors…** は紙座標を共通にした色別 G-code と `PENS.txt` を新しいフォルダーに保存します。K9 などはファイル完了後に手動でペンを交換します。全レイヤーを非表示にしてから戻したときの位置ずれも修正しました。[使い方・CLI・検証範囲](docs/RASTER-COLOR.ja.md) / [v0.10.0 変更内容](docs/releases/v0.10.0.md)

## v0.10.0 の実画面

**Clean line art**：スキャン画像の背景ムラと点ノイズを抑え、細線の中心をプレビューします。

![Penplot-Gcoder v0.10.0 の線画抽出画面](docs/screenshots/studio-v0.10.0-clean-line.png)

**Color hatch**：画像を色別レイヤーに分け、ペンで塗るハッチの軌跡を表示します。

![Penplot-Gcoder v0.10.0 の色別ハッチ画面](docs/screenshots/studio-v0.10.0-color-hatch.png)

## まず試す（実機なし）

1. Windows x64 ビルドの `penplot-studio.exe` を起動。ソースからは下記 `cargo run`。同梱の `examples/alignment-card.svg` を画面にドロップする。
2. 2D の **Move / Scale** では、レイヤーを選んで枠内をドラッグすると移動、角をドラッグすると縦横比を保って拡大・縮小。**Rotate** の丸いハンドルも選択レイヤーだけに作用する。Shift で移動を軸に固定・回転を 15° 刻みにし、Esc で操作を取り消せる。**Edit** の左側で選択レイヤーの幅・高さ・位置を数値で調整できる。**Edit** の右側の **Slice settings → Paths & fill → PATH PLANNING** で輪郭だけ／平行ハッチ／クロスハッチを比較する。実線が描画。ペン上げ移動の破線は下部の Show travel で表示する（初期状態は非表示）。3Dと再生は生成後の **G-code Preview** に集約した。
3. 外枠は原寸 40 × 24 mm。**Fit to usable bed** は全表示レイヤーをまとめて拡縮する操作なので、原寸で使うなら押さない。
4. ファイルを実機で使う段階で、**Edit → Slice settings → Printer & preset settings → MACHINE PROFILE** に接触・退避 Z、送り、実際の可動範囲と取付補正を入力する。**Generate G-code → Preview → Export G-code** で描画用ファイルを出力する。[K9 の実測・手動 HOME・初回テスト](docs/K9.md) / [P1S・Aries の機種プリセットと絶対 Z](docs/MACHINE-PRESETS.md)

生成後は **G-code Preview** で2D / 3Dを切り替え、Playで動きを確認できます。下部の秒数と色付きタイムラインでシークし、現在のG-code行と位置を確認してください。Z exaggerationは1〜12倍の表示倍率です。初期移動・加減速・ファームウェアの処理時間は含みません。

## ワークスペース

- **Edit**: 左にツールボックスとツールオプション、中央にキャンバス、右にLayers / Slice settingsの切替。Move / Scale は統合のまま、回転・図形・文字・Delete・右クリックを使用できます。
- **Import**: ファイルの取り込みと画像の Threshold / Clean line art / Color hatch を調整します。取り込み途中でもタブを往復でき、設定と最後の有効なプレビューを保持します。Add image で確定、Cancel でその画像を取り消します。
- **G-code Preview**: 中央に出力コマンドのプレビュー、右にレイヤー。機械・経路設定は Edit で変更します。既存のスナップショットは自動で置き換えず、更新後は「以前のコマンド」と表示します。**Generate G-code** で現在の結果に更新します。
- 上部の主ボタンは現在の状態に応じて生成・確認・出力に切り替わります。生成後に設定を変えると保存を無効にし、無効な機械設定や描画範囲では保存しません。未確定の画像・文字は確定またはキャンセルが必要です。
- タブ変更では編集内容、選択、カメラ位置と倍率、取り込み設定、Undo/Redo、生成済みプレビューを保持します。760 × 560 以上の画面で左右パネルが幅を抑え、各パネル内をスクロールできます。

### ペン上げ移動の平滑化（v0.7.0）

**Edit → Paths & fill → PATH PLANNING → Smooth pen-up travel (quadratic)** をオンにすると、条件に合う軌跡間の空走だけを緩い二次曲線にできます。既定はオフ（v0.9.0 から新規 K9 プリセットではオン）。描画線・Z・速度は変えません。[空走曲線の使い方と限界](docs/TRAVEL_SMOOTHING.ja.md)

### K9 の開始 G-code（v0.8.0）

**Edit → Printer & preset settings → MACHINE PROFILE → EasyThreed K9 → START G-CODE** で、`M203 X100 Y100`・`M201 X200 Y200`・`M204 P100 T200` を初期値として編集できます。対応する設定命令は純正 AT32 の公開ダンプで確認しましたが、実機の安全性は未確認のため**出力は既定でオフ**。移動指令や EEPROM は変更しません。[設定方法と注意](docs/K9.md#開始-g-codek9-の実験設定)

### K9 の高速寄りプリセット（v0.9.0）

新規 **EasyThreed K9** プリセットは描画 30 mm/s・空走 40 mm/s。各ストロークの最後（最後の1本を含む）で **Before pen up (ms)** の待機（既定 30 ms）を入れ、XY を動かさず **Vertical lift (mm)** の分だけ Z を上げます（既定 2.0 mm、G90 の絶対座標で出力）。その高さを保って次の描画位置へ移動し、空走は可能な区間で二次曲線を使います。短距離・境界近くなどは直線に戻ります。

保存済みの従来プロジェクトは自動変更しません。機械設定で垂直上昇指定をオンにすれば、測定済みの Draw Z を残したまま試せます。CLI ではプロファイルの `k9_lift_mm` と `liftup_delay` を調整し、`--straight-pen-up` で曲線を解除できます。実測した Z・可動域で先にペンを外して空走してください。設定値は指令速度であって実測速度ではありません。実験用 M コードは引き続き既定オフです。

### ソースからビルド

Rustup とプラットフォームの C/C++ リンカーを準備する（Windows は Rust MSVC + Visual Studio Build Tools の C++ ワークロード）。リポジトリの `rust-toolchain.toml` が Rust 1.90.0 を選択し、`Cargo.lock` が依存関係を固定する。初回ビルドは依存関係をダウンロードする。実行時のネット接続は不要。

```sh
cargo run --locked --release --bin penplot-studio
cargo build --locked --release --bins
# ヘッドレス：egui / ウィンドウシステムなし
cargo build --locked --release --no-default-features --bin penplot
```

Windows 出力は `target/release/penplot-studio.exe` と `penplot.exe`。Linux GUI は X11 または Wayland と OpenGL を使用。Linux のネイティブファイルダイアログにはデスクトップポータルが必要。GitHub Actions の **Rust workstation** は Windows と Linux を検査し、成功した Windows ジョブの Artifacts に exe を置く（Release の自動公開はしない）。

## 入力と編集

| 入力 | Rust 版での扱い |
|---|---|
| SVG | viewBox・物理単位・グループ変換・ベジェ/円弧を展開。1 CSS px = 25.4/96 mm。独立したサブパスを結ばない。テキストはパスへ、画像・クリップ・マスク・フィルタ等は事前に輪郭化。省略の警告を確認する。|
| ASCII DXF | モデル空間の LINE、ARC、CIRCLE、ELLIPSE、2D POLYLINE／LWPOLYLINE（bulge）、2D SPLINE（制御点・ノットを持つ 1〜8 次の多項式／有理曲線）。フィット点だけのスプラインは対象外。$INSUNITS を mm に換算し、未指定時は mm として警告。バイナリ DXF、INSERT、3D/メッシュは対象外。|
| PNG / JPEG | DPI と輝度しきい値（反転可能）で、既定の **Outline** は画素セルの外周と穴を、**Centerline** は暗線を細線化して中心の経路だけを抽出。透明部分は白、図の Y 軸を上向きに変換。画像の EXIF 回転・DPI メタデータは自動適用しない。|

- ファイルごとのレイヤー表示・順序・削除、線／矩形／楕円／フリーハンド、Undo/Redo。複数ファイルは元座標で重ねて配置する。
- **Project → Save / Open** で複数レイヤー、描き加えた図形、配置・描画条件と機械設定を単一の `.penplot` に保存する。元画像へのリンクではなく抽出後の形状を格納し、ファイルの再配置や別 PC でも再開できる。読み込み後に Generate で生成・確認して通常／空走を書き出せる。範囲外・空経路・計算中の古い経路は書き出さない。
- 画像の取り込み画面では Threshold、Image DPI、反転、輪郭のみ／ハッチ／クロスハッチを画像ごとに指定。しきい値やトレース方式の計算が終わるまでは直前の経路を表示し、古いプレビューを確定しない。塗り方・間隔・角度は取り込み後もレイヤーごとに変更でき、方式・しきい値・DPI・反転の変更には元画像を再度取り込む。**Centerline** では輪郭やハッチを重ねない。分岐では線をなぞり直さず必要に応じてペンを上げる。極小点・孤立点や太い面の意図した筆順は復元できない。CLI は `--trace centerline`（画像のみ）。
- 左パネル上部の **Min image stroke** は最終配置後の画像経路だけを指定長未満で省く。数値をクリックして mm を入力でき、**Off** で 0（無効）に戻す。輪郭の途中は切らない。プレビュー・通常出力・空走に共通。CLI では `--min-image-stroke MM`。
- ハッチは閉じた塗り領域に限定し、同一グループの穴を偶奇則で除く。近い線を勝手につながない。最適化は同じレイヤーの連続区間で並び替え・開線の逆転を試みる。
- 入力は 16 MiB まで（ベクターは 8 MiB）、画像は 8 MP、ドキュメント全体は 50 万頂点・10 万経路まで。さらに曲線／ハッチ密度による処理上限あり。形状が重すぎる場合は簡略化するかハッチの間隔を広げる。
- **紙面と機械の両方で範囲を検証**。問題があれば保存をブロックする。出力は mm・絶対座標、送り F は mm/min。発熱・押出・自動 HOME・モーター解放は行わない。

## 文字を追加・編集する

**Text…** を開き、本文、Family（書体ファミリ）、Face（コレクション内のフェイス）、Em size（mm）を選び、描き方は標準の **一本線で書く / Write single lines** のまま、**Preview paths → Add text** で独立した文字レイヤーを追加する。本文は日本語・英数混在を含む横書きの複数行に対応する。Anchor X/Y は紙面上の位置。Em size は字面の実測高さではなくフォントの em サイズで、ジョブの拡縮は追加済みの文字にも作用する。

追加後はレイヤー選択後の **Edit text…**、または文字上／レイヤー行の右クリックから再編集できる。変更はプレビュー後の **Apply text** まで確定されず、キャンセル・生成エラーは元の形状を保持する。削除と Undo/Redo は文字レイヤー単位。**外枠を描く / Draw outlines** は文字の穴も閉輪郭として描画する。**一本線で書く / Write single lines** は同じフォントのベクトル輪郭から推定する滑らかな中心軸で、輪郭・塗りつぶしを重ねない。O のような形では通常ひとつのループになる。細い部分やセリフに短い枝が出ることがあるのでプレビューで確認する。フォントに筆順データが加わるわけではない。

- Windows のマシン全体とユーザー別にインストールされたフォントをオフラインで列挙する。**Font file…** から手元の TTF / OTF / TTC / OTC も指定できる。ファイルは 64 MiB、コレクションは 256 フェイスまで。非インストールのフォントは再編集時に同じファイルを選び直す場合がある。
- OpenType のシェーピング、結合文字、対応するリガチャ、双方向のスクリプト処理を行う。必要な文字がない場合はコードポイントを含むエラーを表示する。自動フォールバックで別フォントに変えることはない。
- 可変フォントは既定軸。軸の調整、縦書き、任意の named instance 選択は現版では未対応。ビットマップ専用や描画用の輪郭を持たないカラーグリフは使えない。すべてのフォント／字形を描ける保証ではない。
- `.penplot` には本文・フォントの識別子・保存済み経路を記録し、フォント本体やローカルパスは含めない。フォントがない別 PC でも保存済みの絵と G-code を再現できる。再編集時は元と同じバイト／フェイスを照合し、違うフォントでは新しい経路をプレビューして **Use this replacement font** を選ぶまで適用できない。
- 本文は 2,000 Unicode 文字／100 行。プロジェクト全体の 16 MiB・50 万頂点・10 万経路の制限も適用する。従来の設定だけなら文字を含む保存ファイルは形式 v3、文字なしは v2。新しい画像設定・輪郭なしハッチを含む場合は v4、バケツ塗りを含む場合は v5。既存の v1〜v4 プロジェクトを開ける。旧形式の輪郭設定を継承する。中心線の文字メタデータを含む保存ファイルは v0.4.0 以降で開く。

Linux の実フォントとヘッドレス egui の Unicode／IME イベントで検証している。ネイティブ Windows のフォント列挙・実際の IME 操作と K9 実機動作は未検証。

## CLI

```sh
# 機械に触れずにプリフライト。変換結果をファイルに保存しない
penplot check --x 5 --y 5 examples/alignment-card.svg

# 機種名付きの編集用ひな型を書き出す（値は未校正）
penplot profile-init measured.json --k9
# ここで measured.json を実機の測定値に合わせる

# 手動で HOME し、可動域・Z・オフセットを実測した後のみ
penplot convert --profile measured.json --calibrated --x 5 --y 5 -o PLOT.GCODE examples/alignment-card.svg

# DXF 回転＋余白、SVG クロスハッチ等を実機なしで比較
penplot check --rotate 90 --fit 5 examples/calibration.dxf
penplot check --hatch cross --spacing 1 --angle 45 --optimize examples/alignment-card.svg

# Studio で保存した編集結果を、同じ設定・可視レイヤーで変換
penplot check my-job.penplot
penplot convert --calibrated -o JOB.GCODE my-job.penplot
penplot --help
```

CLI は既存ファイルを上書きしない。エラー時に G-code を部分保存しない。GUI も CLI も同じライブラリで変換し、同じ条件なら出力バイト列は同じ（時刻や入力パスを埋め込まない）。

## 旧版から移行する

`profiles/printers/*.json` の同梱 4 機種は **Load JSON…** または `penplot profile-migrate profiles/printers/K9.json measured.json` で読み込める。**サイズ・原点・XY オフセットのみ**を引き継ぎ、Z・速度・生の G-code テンプレート・ファーム指定・経路設定は流用しない。旧 K9 の空のペン指令、同値の昇降 Z、0.1 mm/s、Klipper 指定を有効な純正機の設定として扱わない。Rust 版の保存形式はバージョン付き JSON。

旧 Python 版の `main.py`・`src/`・既存プロファイルは手を加えず残している。旧 `setup.bat` は **Python 版**を起動する。Rust 版で未移植なのは3D ビューの自由回転（固定等角投影は対応）、2-opt、ドット・スパイラル等の特殊塗り、自由な開始／終了テンプレート、自動ペン交換の機械命令など。現在は **Z 軸リフト専用・ファイル出力のみ**で、FAN/サーボ・USB ストリーム・K9 実機動作は未検証。

## 開発と検証

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --no-default-features
cargo build --locked --release --bins
```

Rust の入口は `src-rs/lib.rs`（変換）、`src-rs/desktop.rs`（GUI）、`src-rs/cli.rs`（CLI）。`tests/pipeline.rs` は実ファイル、穴付き塗り、配置、空走、上書き拒否、同一出力を検査する。

### Selecting and deleting objects

Click a line in Pan, Move / Scale or Rotate to select its object, or select a row in the Layers list. Imported SVG/DXF/images are selected as whole layers; a canvas mark is selected as one continuous stroke. A layer row always targets that whole layer. Delete or the scoped right-click menu removes the selected object, and Ctrl+Z restores it (Ctrl+Y / Ctrl+Shift+Z redo). Right-clicking blank canvas clears the selection. Text/number editing, dialogs, import work and active drags keep their own keys. Deleting an object preserves the placement of the remaining artwork and invalidates generated output until replanning finishes.

The layer stack shows an eye button, a checkerboard geometry thumbnail, and the layer name in each row. Click the row to select it or the eye to toggle drawing/export visibility without repositioning the other visible layers. Blend modes and opacity are not used for pen output.

**Move / Scale** and **Rotate** transform only the selected layer, including when a mark on that layer is selected. Drag a corner to resize about the opposite corner, or enter Width or Height in mm to resize proportionally from the lower-left. Only the explicit **Fit to usable bed** operation fits all visible layers together.
