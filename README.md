# Penplot-Gcoder

SVG・DXF・画像を読み込み、3D プリンター用のペン描画経路を編集・検査して `.GCODE` に保存するオフラインの Rust デスクトップアプリ。Windows 向け GUI と、GUI なしで同じファイルを生成できる CLI がある。**Python・クラウド・プリンターへの接続は不要**。

## v0.19.0: ネオンのサイバーパンクUI

深いネイビーにシアンとマゼンタの光、角張ったパネル、グリッド背景を組み合わせた新しい操作画面です。選択中のタブと主ボタンを強調し、G-code再生では発光するペン位置と現在行を追えます。上部の **演出 / Motion FX** で装飾アニメーションを切り替えられます。

[Windows x64 ZIP v0.19.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.19.0/Penplot-Gcoder-v0.19.0-Windows-x64.zip) | [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/94768b2416a878c690ee461010da14b3a97a3bec/docs/WORKSPACE.ja.md) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/94768b2416a878c690ee461010da14b3a97a3bec/docs/releases/v0.19.0.md)

以下は **v0.19.0のLinux実アプリ** を直接撮影した画面です。紙面とインク色は保持し、Generate → Preview → Export、機械設定、保存形式、生成G-codeは従来どおりです。WindowsのネイティブGUIと実機運転は未検証です。

![v0.19.0 Linux Edit: ネオンの操作画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/94768b2416a878c690ee461010da14b3a97a3bec/docs/screenshots/studio-v0.19.0-linux-edit.png)

![v0.19.0 Linux G-code Preview: ペン位置・現在行・タイムライン](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/94768b2416a878c690ee461010da14b3a97a3bec/docs/screenshots/studio-v0.19.0-linux-preview.png)

[実画面の撮影・操作確認記録](https://github.com/Xenoah/Penplot-Gcoder/blob/94768b2416a878c690ee461010da14b3a97a3bec/docs/screenshots/v0.19.0-capture.md)

## v0.18.1: AirRunを廃止、通常描画に統一

AirRunの切り替え、専用G-code、空走専用の時間表示を削除しました。**Generate → Preview → Export** で、常に設定した描画Zを使うファイルを生成します。色別出力も同じです。旧CLIの `--air-run` は廃止のエラーで停止し、ファイルを作りません。保存済みの図形・機械設定は保持し、再読込後はGenerateから始めます。

[Windows x64 ZIP v0.18.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.18.1/Penplot-Gcoder-v0.18.1-Windows-x64.zip) | [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/1f082993fc10214152b9510b78401f6435bbf3a2/docs/WORKSPACE.ja.md) | [Aries操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/1f082993fc10214152b9510b78401f6435bbf3a2/docs/ARIES-PEN.ja.md) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/1f082993fc10214152b9510b78401f6435bbf3a2/docs/releases/v0.18.1.md)

新版のネイティブ画面は未撮影です。下は **v0.17.10のLinux実画面（旧版・参考）** で、現在のUIとはAirRun表示が異なります。実機運転は未検証です。

![旧版参考: v0.17.10 Linux G-code Preview](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/1f082993fc10214152b9510b78401f6435bbf3a2/docs/screenshots/studio-v0.17.10-linux-2d.png)

## v0.18.0: Voxelab Ariesの冷間ペンジョブ

VoxelMaker／FlashPrint系の提供サンプルをもとに、中心XY原点とペン用の開始・終了処理を追加しました。加熱・押出・温度待ちは出力せず、ペンの描画Zと退避Zを使います。開始原点復帰と終了退避は個別設定で、既定は無効です。旧プロジェクトの出力形式は保持します。

[Windows x64 ZIP v0.18.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.18.0/Penplot-Gcoder-v0.18.0-Windows-x64.zip) | [Aries操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/3ce2c034c95b29321776f1a510c096406d09485c/docs/ARIES-PEN.ja.md) | [未校正プロファイル](https://github.com/Xenoah/Penplot-Gcoder/blob/3ce2c034c95b29321776f1a510c096406d09485c/examples/aries-pen-profile.json) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/3ce2c034c95b29321776f1a510c096406d09485c/docs/releases/v0.18.0.md)

**実測したペン高さの設定が必要です。Aries実機での冷間実行は未検証です。** この版の実画面は未撮影です。今回のクラウド環境ではデスクトップ操作機能を利用できず、GUI内部の生成→確認→出力とCLIをテストしています。以下は画面構成の参考となる **v0.17.10のLinux実画面** です。

![参考: v0.17.10 Linux G-code Preview](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/3ce2c034c95b29321776f1a510c096406d09485c/docs/screenshots/studio-v0.17.10-linux-2d.png)

## v0.17.10: Rust 1.97互換と配布ガイドの整備

描画幅23箇所のf32型を明示し、文字経路処理のループを新しいClippyでも警告なしにしました。配布用Rustは1.90を維持し、CIにRust 1.97の検査を追加しました。ZIPには現在版を含む全リリースノートとレビュー用SVGを同梱し、READMEからオフラインでも参照できます。

[Windows x64 ZIP v0.17.10](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.10/Penplot-Gcoder-v0.17.10-Windows-x64.zip) | [Review status](https://github.com/Xenoah/Penplot-Gcoder/blob/480d9904e9f291626376301ab274e00580b4d0a0/docs/REVIEW-v0.16.0.ja.md) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/480d9904e9f291626376301ab274e00580b4d0a0/docs/releases/v0.17.10.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/480d9904e9f291626376301ab274e00580b4d0a0/docs/WORKSPACE.ja.md)

以下は **v0.17.10のLinux実画面** です。公開サンプルを使い、アプリのウィンドウを直接撮影しました。2D／3Dとも現在行1439と前後のG-codeを表示し、3Dでは紙面を基準にしたペンの上下を確認できます。

![v0.17.10 Linux 2D: 現在行と前後のG-code](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/480d9904e9f291626376301ab274e00580b4d0a0/docs/screenshots/studio-v0.17.10-linux-2d.png)

![v0.17.10 Linux 3D: 紙面上の文字とペン上げ](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/480d9904e9f291626376301ab274e00580b4d0a0/docs/screenshots/studio-v0.17.10-linux-3d.png)

![v0.17.10 Linux P1S: G-codeを出力しないレイアウト経路確認](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/480d9904e9f291626376301ab274e00580b4d0a0/docs/screenshots/studio-v0.17.10-linux-layout.png)

Rust 1.90／1.97の双方で178テストとClippyを確認。Windows実GUIではGenerate→Preview→Export、再生時のコード追従、Export後の表示保持を確認しました。[撮影・確認記録](https://github.com/Xenoah/Penplot-Gcoder/blob/480d9904e9f291626376301ab274e00580b4d0a0/docs/screenshots/v0.17.10-capture.md)。実機運転は未検証です。

## v0.17.9: G-code読み取りの前提を明確化

非ASCIIのパラメータでパニックする問題を修正し、片軸だけの絶対G1移動、行内コメント、G4 Sによる秒指定の待機に対応しました。未対応の命令・座標モード・不正な数値がある場合は、途中までの不正確な再生を取り消し、該当行を表示します。

[Windows x64 ZIP v0.17.9](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.9/Penplot-Gcoder-v0.17.9-Windows-x64.zip) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/6032db4e4272672a873f5a0f58bcacd7f7c8ccb6/docs/releases/v0.17.9.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/6032db4e4272672a873f5a0f58bcacd7f7c8ccb6/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.8: プレビュー操作の日本語表示

日本語切り替えに、再生・一時停止・先頭／末尾・動作凡例・表示リセット・ズーム案内・ペン上げ・コード一覧・追従再開を接続しました。生成／出力とレイアウト経路プレビューの主要操作・説明も日本語で表示します。切り替えても再生位置は変わりません。

[Windows x64 ZIP v0.17.8](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.8/Penplot-Gcoder-v0.17.8-Windows-x64.zip) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/dce2d3e79c1b3f39eea2a88861a7dd7e1667a5ad/docs/releases/v0.17.8.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/dce2d3e79c1b3f39eea2a88861a7dd7e1667a5ad/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.7: 低フレームレートでも実時間で再生

1フレームの経過時間を0.1秒で打ち切る処理を廃止し、低フレームレートでも設定した倍率で再生します。一時停止中は進めず、負の時間や非有限値は無視します。

[Windows x64 ZIP v0.17.7](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.7/Penplot-Gcoder-v0.17.7-Windows-x64.zip) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/9538aacdc337d80c2f462d261d6f60236a6c4ba4/docs/releases/v0.17.7.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/9538aacdc337d80c2f462d261d6f60236a6c4ba4/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.6: Export後の表示状態を保持

確認中のG-codeを保存したときは、保存先だけを更新します。再生位置・再生速度・再生状態・ズーム・移動・2D／3D・Z倍率・ペン上げ表示・コード一覧と追従設定を保持します。新しくGenerateしたときは新しいスナップショットへ切り替えます。

[Windows x64 ZIP v0.17.6](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.6/Penplot-Gcoder-v0.17.6-Windows-x64.zip) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/b1e900cf5c9b7ca5022dc32d5341d1df15fdd9d0/docs/releases/v0.17.6.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/b1e900cf5c9b7ca5022dc32d5341d1df15fdd9d0/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.5: スクロールとズームの操作を分離

Previewの通常ホイールはページのスクロールに使います。経路のズームはCtrl／Cmd＋ホイール、またはピンチで行い、カーソル位置を中心に拡大します。ドラッグ移動とReset viewは従来どおりです。

[Windows x64 ZIP v0.17.5](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.5/Penplot-Gcoder-v0.17.5-Windows-x64.zip) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/ba0df1c730325986b85acbda84dc793efc9ea7c1/docs/releases/v0.17.5.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/ba0df1c730325986b85acbda84dc793efc9ea7c1/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.4: タイムラインの視認性と時間割合

Draw／Travel／Lift／Lower／Dwellを固定色で表示し、凡例と一致させました。黒やオレンジのインクでも動作を区別できます。各表示列に含まれる動作時間を合計して描画し、大きなファイルでも先頭命令だけで全体を塗る問題を解消しました。インク色は経路キャンバスに反映されます。

[Windows x64 ZIP v0.17.4](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.4/Penplot-Gcoder-v0.17.4-Windows-x64.zip) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/10a8d0ba139785f2a56725c8b7bd90442a64658d/docs/releases/v0.17.4.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/10a8d0ba139785f2a56725c8b7bd90442a64658d/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.3: 大きな経路を欠けずに表示

24,000区間を超える経路でも区間を間引かず表示します。連続した同色・同種の移動をポリラインにまとめて保持し、ペン上げ・色変更・停止をまたいで線を接続しません。再生中は完了部分・未完了部分・現在位置を同じ全経路から描画します。

[Windows x64 ZIP v0.17.3](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.3/Penplot-Gcoder-v0.17.3-Windows-x64.zip) | [Release notes](https://github.com/Xenoah/Penplot-Gcoder/blob/b1322171eb417db04315686def8b7d8cbef5edd6/docs/releases/v0.17.3.md) | [Guide](https://github.com/Xenoah/Penplot-Gcoder/blob/b1322171eb417db04315686def8b7d8cbef5edd6/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。前版v0.17.1のLinux実画面を基本表示の参考として掲載しています。

## v0.17.2：出力制限中の機種でも経路を確認

P1S／Z未設定のAriesでも **Preview layout route** で経路順とペン上げを確認できます。高さ・速度は模式表示で、G-codeの生成・出力制限は維持します。

[Windows x64 ZIP v0.17.2](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.2/Penplot-Gcoder-v0.17.2-Windows-x64.zip) · [変更内容](https://github.com/Xenoah/Penplot-Gcoder/blob/ee34e7ca291f7a898cd3620caddb3051a03442fc/docs/releases/v0.17.2.md) · [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/ee34e7ca291f7a898cd3620caddb3051a03442fc/docs/WORKSPACE.ja.md)

この版の専用スクリーンショットは未掲載です。基本表示の実画面は下のv0.17.1欄に掲載しています。

## v0.17.1：3Dの向きと紙面の高さを修正

3Dを紙の表側から見下ろす向きへ修正し、文字の鏡像を解消しました。紙面を実測Draw Zに合わせ、描画線が紙から浮く問題も修正しています。Zの表示倍率を変えても描画線は紙面上に残り、G-codeの座標・速度・内容は変わりません。

[Windows x64 ZIP v0.17.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.1/Penplot-Gcoder-v0.17.1-Windows-x64.zip) / [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/ae2530acd853def36118fb7420ac22101821bede/docs/WORKSPACE.ja.md) / [変更内容と検証](https://github.com/Xenoah/Penplot-Gcoder/blob/ae2530acd853def36118fb7420ac22101821bede/docs/releases/v0.17.1.md)

以下はv0.17.1のLinux実画面です。同梱の文字サンプルから取り出した公開パスを使用しています。

![v0.17.1 Linux実画面：2Dの文字](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/ae2530acd853def36118fb7420ac22101821bede/docs/screenshots/studio-v0.17.1-linux-2d.png)

![v0.17.1 Linux実画面：紙の表側から見た3Dの文字](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/ae2530acd853def36118fb7420ac22101821bede/docs/screenshots/studio-v0.17.1-linux-3d.png)

## ダウンロード（v0.17.0）

[Windows x64 ZIP v0.17.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.17.0/Penplot-Gcoder-v0.17.0-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.17.0) ／ [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/924b9ba054c70adda571379a674c283316fd2900/docs/WORKSPACE.ja.md)

**再生に合わせてG-code一覧が滑らかに自動スクロールします。** 現在の命令を行番号と色付きハイライトで表示し、前後の行を確認できます。一覧をホイールやスクロールバーで手動閲覧すると追従だけが外れ、**Resume follow** で再生位置へ戻れます。

広い画面では経路の右側、狭い画面では下側に一覧を表示。2D / 3D・速度変更・シークは同じ再生位置を共有し、Copy / Exportは常に生成済みファイル全体を扱います。

[同一コミットのWindows/Linux CI](https://github.com/Xenoah/Penplot-Gcoder/actions/runs/46414507934)で全機能166件・GUIなし97件、fmt・Clippy・releaseビルドが成功。Linux実アプリで生成・再生・手動閲覧・追従復帰・3Dを確認しました。Windows実GUI、Linux保存ダイアログの完了、実機は未確認です。

### v0.17.0 の Linux 実画面

同梱の公開サンプル `alignment-card.svg` を使用した実アプリです。Windows版の画像ではありません。画像をクリックすると原寸で確認できます。

[![v0.17.0 Linux実画面：現在行に追従するG-code一覧](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/924b9ba054c70adda571379a674c283316fd2900/docs/screenshots/studio-v0.17.0-linux-live-code.png)](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/924b9ba054c70adda571379a674c283316fd2900/docs/screenshots/studio-v0.17.0-linux-live-code.png)

[![v0.17.0 Linux実画面：3Dの空走とG-code現在行](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/924b9ba054c70adda571379a674c283316fd2900/docs/screenshots/studio-v0.17.0-linux-3d-code.png)](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/924b9ba054c70adda571379a674c283316fd2900/docs/screenshots/studio-v0.17.0-linux-3d-code.png)

## 旧版のダウンロード（v0.16.0）

[Windows x64 ZIP v0.16.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.16.0/Penplot-Gcoder-v0.16.0-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.16.0) ／ [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/bf6620a6b1de0d3b761c085a9c53c300717f7392/docs/WORKSPACE.ja.md)

**G-code Previewでホイールズームと、タイムライン・3D再生が使えます。** カーソル中心に拡大・縮小し、ドラッグで移動、Reset viewで全体へ戻します。Editは2D編集専用にしました。

生成後に **Play / Pause**、**Start / End**、0.25〜100倍速、秒数スライダーと色付きタイムラインで、出力順を確認できます。**2D / 3D** は再生位置を共有。現在の命令行・紙上XY・指令Z・F値を表示します。

移動・Z上下・待機は生成済みG-codeから求めます。初期位置が不明な最初のXY/Z移動、実機の加減速・ファームウェア制限・干渉は再現しません。ズームや再生はG-codeを変更せず、Exportは全ファイルを保存します。

[同一コミットのWindows/Linux CI](https://github.com/Xenoah/Penplot-Gcoder/actions/runs/46270234763)で全機能164件・GUIなし97件、fmt・Clippy・releaseビルドを検証。Windowsの実GUIでも2D/3D再生・ズーム・シーク・G-code保存を確認しました。実機は未操作です。

### v0.16.0 の Linux 実画面

公開タグ `v0.16.0`（`bf6620a6b1de0d3b761c085a9c53c300717f7392`）をクラウドLinuxで実行し、同梱の `alignment-card.svg` を生成した画面です。**Windows版の画像ではありません。** 画像をクリックすると原寸で確認できます。

**2D：描画途中のタイムラインと再生操作（80.17秒で一時停止）。**

[![v0.16.0 Linux実画面：2Dタイムライン・再生操作・現在命令](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-2d.png)](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-2d.png)

**3D：ペンを上げた空移動（84.23秒、指令Z=5 mmで一時停止）。オレンジは空走、Z表示は3倍に誇張しています。**

[![v0.16.0 Linux実画面：3Dのペン上昇・空走とタイムライン](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-3d.png)](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/studio-v0.16.0-linux-3d.png)

[撮影条件・画像ハッシュ](https://github.com/Xenoah/Penplot-Gcoder/blob/d7006affbca3b2ccfbb25b281c59d36172a6c9b6/docs/screenshots/v0.16.0-linux-capture.md)

## 旧版のダウンロード（v0.15.0）

[Windows x64 ZIP v0.15.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.15.0/Penplot-Gcoder-v0.15.0-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.15.0) ／ [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/4f83dde1640a2a0b9ee7bb42f1ffe84821527fb8/docs/WORKSPACE.ja.md)

**Import → Edit → Generate → Preview → Export** の流れを整理しました。上部の主ボタンが状態に応じて切り替わり、変更後は **Regenerate G-code** で再生成します。

取り込み完了後はEditへ移動。右側は **Layers / Slice settings** を切り替え、右上にはプリンター名とプリセット名を常時表示します。**Printer / preset settings…** から機械設定へ直接移動できます。画像の **Add image / Cancel** はスクロールしても隠れません。

生成済みPreviewは用紙と経路を大きく表示し、**Export G-code…** で保存します。色別の別ファイル出力は **More exports → Export colors…** です。生成後の変更は再生成が必要です。

### v0.15.0 の実画面

Linux実アプリで同梱color-card.pngをColor hatchで取り込み、用紙へフィットして撮影しました。アプリのウィンドウのみを掲載しています。

![EditのレイヤーとGenerate](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/4f83dde1640a2a0b9ee7bb42f1ffe84821527fb8/docs/screenshots/studio-v0.15.0-edit.png)

![大きな生成済みPreviewとExport](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/4f83dde1640a2a0b9ee7bb42f1ffe84821527fb8/docs/screenshots/studio-v0.15.0-preview.png)

[同一コミットのWindows/Linux CI](https://github.com/Xenoah/Penplot-Gcoder/actions/runs/46264377933)で全機能164件・GUIなし97件、fmt・Clippy・releaseビルドが成功。Windows ZIPの実CLI出力、Linux実GUIの取り込み・設定・生成・プレビューの遷移を確認。WindowsのGUI操作、GUI保存ダイアログでの保存完了、実機動作は未確認です。

## 旧版のダウンロード（v0.14.1）

[Windows x64 ZIP v0.14.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.14.1/Penplot-Gcoder-v0.14.1-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.14.1) ／ [操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/0c124ce50ffc1ba6b3db1aee16f3bf9d4aef7e65/docs/WORKSPACE.ja.md)

**スライス設定をEditに移し、右上へプリンター名とプリセット名を表示しました。** Edit右側の **SLICE SETTINGS** から、経路・ハッチ、画像経路フィルター、機械・Z高さ・速度を変更できます。右上には現在の機種と保存プロファイルの名前を全タブで表示します。

**Editで設定 → Generate G-code → Preview → Export**。設定を変更したら再生成してください。Previewの **Edit slicing settings** から編集へ戻れます。

### v0.14.1 の実画面

Linux実アプリで同梱文字例を開き、K9を選択・用紙へフィットして撮影しました。プリセット名を「K9 - text demo」に変更した状態です。

![Editのスライス設定と右上の機種・プリセット](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/0c124ce50ffc1ba6b3db1aee16f3bf9d4aef7e65/docs/screenshots/studio-v0.14.1-edit.png)

![生成済みG-codeをPreviewで確認してExport](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/0c124ce50ffc1ba6b3db1aee16f3bf9d4aef7e65/docs/screenshots/studio-v0.14.1-preview.png)

Linux実GUIで設定変更・生成・プレビュー、CLIで実ファイル出力を確認。Linux保存ダイアログの完了・Windows GUI・実機は未確認です。

## 旧版のダウンロード（v0.14.0）

[Windows x64 ZIP v0.14.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.14.0/Penplot-Gcoder-v0.14.0-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.14.0) ／ [文字の操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/bd35d411837c9bea87cb9b40161584398bf77ed7/docs/TEXT-WRITING.ja.md)

**文字の接点でペンを上げずに続けて描く機能を追加しました。** PATH PLANNING の **Continuous text strokes** をオンにし、**Generate G-code → Preview → Export** と進めます。保存済みの一本線文字に、元フォントなしで適用できます。新規文書ではオン、旧プロジェクトは従来動作を保持してオフで開きます。

同梱例のペン下げは **80回 → 27回**。輪は接点から回り、分岐の戻りは元の線上に限定します。濁点など離れた部分は上げます。同じ線を戻ると濃くなる場合があり、正確な手書きの筆順は保証しません。

## v0.14.0 の実画面

同じLinux実アプリ・同じ文書で、切り替え前後にG-codeを生成した実画面です。オレンジはペン上げ中の移動です。

![連続描画オフ：80経路、79区間のペン上げ移動](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/bd35d411837c9bea87cb9b40161584398bf77ed7/docs/screenshots/studio-v0.14.0-before.png)

![連続描画オン：27経路、26区間のペン上げ移動](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/bd35d411837c9bea87cb9b40161584398bf77ed7/docs/screenshots/studio-v0.14.0-continuous.png)

全機能161件・GUIなし97件の回帰テストを実施。Linux実GUIで切替・再生成・プレビュー、CLIで実ファイル出力を確認。Linux保存ダイアログの完了、Windows実操作・IME入力、実機描画・彫刻精度は未確認です。

## 旧版のダウンロード（v0.13.1）

[Windows x64 ZIP v0.13.1](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.13.1/Penplot-Gcoder-v0.13.1-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.13.1) ／ [文字の操作ガイド](https://github.com/Xenoah/Penplot-Gcoder/blob/9c2a311ef1851c36dd3f0d1da6977fdf2bed5fe4/docs/TEXT-WRITING.ja.md)

**フォント未検出で文字を追加・編集できない状態を修正しました。** 使える書体を選択し、警告が表示されていても **Preview paths → この書体で適用 / Apply replacement** と進めます。追加・適用・キャンセルはダイアログ下部へ常時表示。ファイルから読み込んだ書体は、アプリを閉じるまで次の追加・再編集へ引き継ぎます。

## v0.13.1 の実画面

Linux の実アプリで、元フォントがない状態から代替書体をプレビュー・適用し、新規文字を追加して G-code を生成した画面です。

![フォント未検出の警告が出てもプレビュー・適用へ進める実画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/9c2a311ef1851c36dd3f0d1da6977fdf2bed5fe4/docs/screenshots/studio-v0.13.1-font-recovery.png)

![文字の追加後に生成したG-codeと2レイヤーの実画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/9c2a311ef1851c36dd3f0d1da6977fdf2bed5fe4/docs/screenshots/studio-v0.13.1-added-gcode.png)

全機能153件・GUIなし90件の回帰テストを実施。Windowsの実操作・実IME入力、ネイティブ保存ダイアログ完了と実機描画・彫刻精度は未検証です。フォント本体は同梱せず、適用前の保存済み経路を保持します。

## 旧版のダウンロード（v0.13.0）

[Windows x64 ZIP v0.13.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.13.0/Penplot-Gcoder-v0.13.0-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.13.0) ／ [操作ガイド：一本線の文字](https://github.com/Xenoah/Penplot-Gcoder/blob/c6b921b9db4eeb682997ea3700d3d8dd2e907305/docs/TEXT-WRITING.ja.md)

フォントの元の曲線から、滑らかな一本線の描画経路を生成します。**Text… → 一本線で書く → Preview paths → Add text** で文字を配置し、**1. Generate G-code → 2. Preview → 3. Export** の順に確認・保存します。旧版で保存した文字は、Edit text… から再生成すると新方式になります。

## v0.13.0 の実画面

Linux 版の実アプリで、f.k 機械彫刻から文字を再生成し、G-code をプレビューした画面です。

![v0.13.0 元フォントから生成した滑らかな一本線の文字](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/c6b921b9db4eeb682997ea3700d3d8dd2e907305/docs/screenshots/studio-v0.13.0-text.png)

![v0.13.0 文字から生成した描画用G-codeの実画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/c6b921b9db4eeb682997ea3700d3d8dd2e907305/docs/screenshots/studio-v0.13.0-text-gcode.png)

「The exact saved font is unavailable」は保存時のフォントが見つからない案内です。保存済み経路の表示・生成・出力は可能です。文字内容を編集する場合は **Font file…** から OTF／TTF を選んでください。[f.k 機械彫刻](https://font.kim/) は別途取得が必要で、フォント本体は同梱していません。

Windows/Linux の CI・全機能150件・GUIなし90件のテストと配布ZIPのコミット照合が成功。Windows の保存済み経路表示と Linux の再生成・G-codeプレビューを確認しています。実操作でのファイル保存完了・Windowsの実IME入力・実機の描画／彫刻精度は未検証です。

## 旧版のダウンロード（v0.12.0）

[Windows x64 ZIP v0.12.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.12.0/Penplot-Gcoder-v0.12.0-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.12.0) ／ [操作ガイド：ペン幅・生成・保存](https://github.com/Xenoah/Penplot-Gcoder/blob/f1b942d923a1b2fd14ebb9098d3a7825d41e7146/docs/PEN-WIDTH.ja.md) ／ [バケツ塗りの使い方](https://github.com/Xenoah/Penplot-Gcoder/blob/f1b942d923a1b2fd14ebb9098d3a7825d41e7146/docs/BUCKET-FILL.ja.md)

## v0.12.0 の実画面

指定ペン幅より細い画像の線・狭い塗り部分を省略し、**1. Generate G-code → 2. Preview → 3. Export** の順に生成・確認・保存します。編集後は再生成が必要です。以下は同梱の合成素材を使った Linux 版の実アプリ画面です。

![v0.12.0 ペン幅を考慮した水玉・斜線・クロスハッチの実画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/f1b942d923a1b2fd14ebb9098d3a7825d41e7146/docs/screenshots/studio-v0.12.0-pen-width.png)

![v0.12.0 生成済みG-codeのプレビューとExportの実画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/f1b942d923a1b2fd14ebb9098d3a7825d41e7146/docs/screenshots/studio-v0.12.0-gcode-preview.png)

画像の幅判定は取り込み時のDPI基準です。取り込み後の拡縮では再解析しないため、最終寸法に合うDPIで再取り込みしてください。塗りの余白は配置後の紙上mmで計算します。実機描画・Windows GUI・Linux保存ダイアログは未検証です。

## 旧版のダウンロード（v0.11.0）

[Windows x64 ZIP v0.11.0](https://github.com/Xenoah/Penplot-Gcoder/releases/download/v0.11.0/Penplot-Gcoder-v0.11.0-Windows-x64.zip) ／ [リリースノート](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.11.0) ／ [バケツ塗りの使い方](https://github.com/Xenoah/Penplot-Gcoder/blob/v0.11.0/docs/BUCKET-FILL.ja.md)

## v0.11.0 の実画面

バケツで閉じた領域を選び、水玉・斜線・クロスハッチングで塗り分けます。密度で濃淡を変え、スライス前にグレースケールで仕上がりを確認できます。写真は Linux 版の実アプリです。

![v0.11.0 水玉35%、斜線50%、クロスハッチ70%の実画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/e9b002eaed284887bbd06831bbc43c1f16724f90/docs/screenshots/studio-v0.11.0-bucket.png)

![v0.11.0 クロスハッチの密度を20%に下げた実画面](https://raw.githubusercontent.com/Xenoah/Penplot-Gcoder/e9b002eaed284887bbd06831bbc43c1f16724f90/docs/screenshots/studio-v0.11.0-bucket-light.png)

[v0.10.0 の線画抽出・色別ハッチの画面](https://github.com/Xenoah/Penplot-Gcoder/releases/tag/v0.10.0)

---

以下のソースからの手順は、main の旧版（v0.1.0）向けです。最新版は上の配布版と操作ガイドを参照してください。

## まず試す（実機なし）

1. Windows x64 ビルドの `penplot-studio.exe` を起動。ソースからは下記 `cargo run`。同梱の `examples/alignment-card.svg` を画面にドロップする。
2. **Artwork** で配置・回転・レイヤー順を変え、**Route** で輪郭だけ／平行ハッチ／クロスハッチを比較する。実線が描画、破線がペン上げ移動。タイムラインでストローク順を追える。**3D lifts** は機械設定の上下 Z とストローク間のリフトを固定視点で立体表示し、Z は 1〜12 倍に誇張できる（[画面例](docs/studio-lifts.png)）。実機の干渉判定ではない。
3. 外枠は原寸 40 × 24 mm。**Fit** は余白を残して拡縮するので、原寸のまま使うなら Scale = 1。図形は回転→拡縮し、回転後外接枠の左下を紙面 X/Y に合わせる。
4. ファイルを実機で使う段階で、**Edit → Slice settings → Printer & preset settings → MACHINE PROFILE** に接触・退避 Z、送り、実際の可動範囲と取付補正を入力する。**Generate G-code → Preview → Export G-code** で描画用ファイルを出力する。[K9 の実測・手動 HOME・初回テスト](https://github.com/Xenoah/Penplot-Gcoder/blob/1f082993fc10214152b9510b78401f6435bbf3a2/docs/K9.md) / [P1S・Aries の機種プリセットと絶対 Z](https://github.com/Xenoah/Penplot-Gcoder/blob/1f082993fc10214152b9510b78401f6435bbf3a2/docs/MACHINE-PRESETS.md)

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
| PNG / JPEG | DPI と輝度しきい値（反転可能）で黒領域の**外周・穴**を抽出。暗線の中心線ではなく、画素セルの境界を描く。透明部分は白、図の Y 軸を上向きに変換。画像の EXIF 回転・DPI メタデータは自動適用しない。|

- ファイルごとのレイヤー表示・順序・削除、線／矩形／楕円／フリーハンド、Undo/Redo。複数ファイルは元座標で重ねて配置する。
- **Project → Save / Open** で複数レイヤー、描き加えた図形、配置・描画条件と機械設定を単一の `.penplot` に保存する。元画像へのリンクではなく抽出後の形状を格納し、ファイルの再配置や別 PC でも再開できる。機械の校正確認は保存せず、開き直すと未確認に戻る。
- ハッチは閉じた塗り領域に限定し、同一グループの穴を偶奇則で除く。近い線を勝手につながない。最適化は同じレイヤーの連続区間で並び替え・開線の逆転を試みる。
- 入力は 16 MiB まで（ベクターは 8 MiB）、画像は 8 MP、ドキュメント全体は 50 万頂点・10 万経路まで。さらに曲線／ハッチ密度による処理上限あり。形状が重すぎる場合は簡略化するかハッチの間隔を広げる。
- **紙面と機械の両方で範囲を検証**。問題があれば保存をブロックする。出力は mm・絶対座標、送り F は mm/min。発熱・押出・自動 HOME・モーター解放は行わない。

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

旧 Python 版の `main.py`・`src/`・既存プロファイルは手を加えず残している。旧 `setup.bat` は **Python 版**を起動する。Rust 版で未移植なのは3D ビューの自由回転（固定等角投影は対応）、2-opt、ドット・スパイラル等の特殊塗り、自由な開始／終了テンプレート、色別ペン交換の機械命令など。現在は **Z 軸リフト専用・ファイル出力のみ**で、FAN/サーボ・USB ストリーム・K9 実機動作は未検証。

## 開発と検証

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --no-default-features
cargo build --locked --release --bins
```

Rust の入口は `src-rs/lib.rs`（変換）、`src-rs/desktop.rs`（GUI）、`src-rs/cli.rs`（CLI）。`tests/pipeline.rs` は実ファイル、穴付き塗り、配置、空走、上書き拒否、同一出力を検査する。
