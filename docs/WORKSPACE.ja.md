# 取り込み・編集・生成・確認・出力（v0.15.0）

## 基本の流れ

1. **Import…** または **Add artwork…** でSVG / DXF / PNG / JPEGを読み込みます。文字は **Text…**、手描きはEdit左側のツールから追加できます。
2. ベクターの取り込み成功後は **Edit** へ戻り、追加したレイヤーを選択します。画像ではImport画面で抽出方法を調整し、下部の **Add image** で確定します。Add image / Cancelは設定をスクロールしても画面内に残ります。画像が複数ある場合は次の画像を処理し、最後にEditへ戻ります。警告がある場合はImportに残り、内容を確認して **Continue to Edit** へ進みます。
3. **Edit** 左側で配置・描画・バケツ塗りを操作します。右側は **Layers / Slice settings** を切り替えます。設定を開いてもレイヤー一覧が長い設定の下に埋もれません。
4. **Generate G-code** で生成すると、自動的に **G-code Preview** へ移ります。用紙上の経路を確認し、主ボタンの **Export G-code…** で同じコマンドを保存します。
5. 色別の別ファイル出力は、生成済みPreviewの **More exports → Export colors…** です。

## 次に押す主ボタン

| 状態 | 主ボタン |
|---|---|
| 何もない文書 | Add artwork… |
| 取り込み済み・Import画面 | Continue to Edit |
| 編集後・生成前 | Generate G-code |
| 生成済みでEditへ戻った | Review G-code（同じ生成結果へ戻る） |
| 生成済みPreview | Export G-code… |
| 生成後に配置・設定・Air runを変更 | Regenerate G-code |
| 未確定の文字・画像・移動 | 確定操作を案内。生成と出力は待機 |

古いプレビューは保持して「Snapshot of earlier commands」と表示します。Air runの切替も再生成が必要です。**Air run (pen up)** は全経路ペン上げの空走です。描画用ファイルを作るときはオフにして生成します。

## プリンターとスライス設定

右上の **Printer / プリンター** と **Preset / プリセット** は現在の設定を全タブで表示します。プリセット名は保存プロファイルの名前です。機種情報がない汎用設定は **Custom Cartesian**、長い名前は省略表示され、マウスを重ねると全文を確認できます。

右上の **Printer / preset settings…** はEditの機械設定を直接開きます。**Slice settings** の項目は次のとおりです。

- **Paths & fill**：Continuous text strokes、空走最適化・平滑化、全体のハッチ。
- **Image path filter**：Min image stroke。画像由来の短い経路を省く長さで、取り込み時のペン幅による細部除外とは別です。
- **Printer & preset settings**：機種選択、JSON読み込み・保存、プリセット名、ベッド、補正、Z高さ、速度、K9開始G-code。

機種プリセットの選び直しは実測値を初期値へ戻します。校正した設定はプロジェクトまたはJSONへ保存してください。ファイル形式、紙座標、K9の出力動作はv0.14.1と同じです。

![Editの実画面](screenshots/studio-v0.15.0-edit.png)

![生成済みPreviewの実画面](screenshots/studio-v0.15.0-preview.png)
