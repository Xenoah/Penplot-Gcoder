# Editで設定し、生成・確認・出力する（v0.14.1）

1. **Edit** で配置・文字・バケツ塗りを編集します。
2. 右上の **Printer / プリンター** と **Preset / プリセット** を確認します。プリセットは保存プロファイルの名前です。K9・P1S・Ariesは機種情報を表示し、機種情報のない汎用設定は **Custom Cartesian** と表示します。長い名前は省略表示され、マウスを重ねると全文を確認できます。
3. Edit右側の **SLICE SETTINGS** を調整します。
   - **Paths & fill**：Continuous text strokes、空走最適化・平滑化、全体のハッチ。
   - **Image path filter**：Min image stroke。画像由来の短い経路を省く長さです。画像取り込み時のペン幅による細部除外とは別です。
   - **Printer & preset settings**：機種選択、JSON読み込み・保存、プリセット名、ベッド、補正、Z高さ、速度、K9開始G-code。
4. **1. Generate G-code** を押すと **G-code Preview** へ移り、生成済みの経路を確認できます。
5. **3. Export** で、その確認中のコマンドを保存します。設定を変更したい場合は **Edit slicing settings** または **Edit** タブへ戻り、変更後に再生成します。

右上の名前は現在の設定です。設定変更後に残る古いプレビューは「Snapshot of earlier commands」と表示され、再生成するまでExportできません。

スライス設定は折りたたみ式で、右側をスクロールできます。機種プリセットの選び直しは実測値を初期値へ戻すため、校正した設定はプロジェクトまたはJSONへ保存してください。保存形式、紙座標、K9の出力動作はv0.14.0と同じです。

![Editの実画面](screenshots/studio-v0.14.1-edit.png)

![生成済みPreviewの実画面](screenshots/studio-v0.14.1-preview.png)
