# onchain-qa

[English](README.md) | **中文**

一套用來檢查「加密貨幣風險檢查工具」答案對不對的測試工具包。同一份核心同時發布成 Rust crate、npm 套件和 Go module，三者的輸出逐字相同。

## 這個工具在解決什麼問題？

交易所或銀行收到加密貨幣時，會把對方的錢包地址貼進 **KYT 工具**（Know Your Transaction，交易風險檢查）。
工具會回答類似「低風險」或「高風險：和詐騙有關」這樣的結果。可以把它想成**錢包地址的信用檢查**。

這個答案決定了真實的錢會怎麼處理：誤判成*低風險*，詐騙的錢就會被放行；誤判成*高風險*，無辜客戶的帳戶就會被凍結。
但除了廠商自己，沒有人看得到這些工具內部怎麼運作。所以測試方法就跟改考卷一樣：**拿已經知道正確答案的題目去問它**，再對答案。
這個工具包提供的就是：題目、正確答案，以及檢查結果的工具。

在一份[針對三個 KYT 工具的研究](https://github.com/estateangela/onchain-analytics-qa-kit)中，其中一個工具對
「真實的已知地址」、「從沒用過的全新地址」和「打錯字的地址」，都回答 *「低風險，100 分」*。
正確答案應該分別是「它真正的風險」、「沒有資料」和「無效地址」。`onchain-qa address gen` 產生的就是這類測試輸入。

| 指令 | 白話說明 |
|---|---|
| `address gen` | 產生 8 個刁鑽的測試地址，並說明正確的工具應該怎麼回答 |
| `address validate` | 這個地址在 TRON、EVM 鏈、比特幣或 Solana 上有效嗎？無效的話，原因是什麼？ |
| `address detect` | 這是哪條鏈的地址？打錯字的話，它看起來像哪條鏈、錯在哪裡？ |
| `ledger check` | 一份匯出的交易紀錄，帳對得起來嗎？還是少了什麼？ |
| `cases` | 13 個 KYT 工具測試案例的清單 |

每個指令的詳細說明請看 [npm 套件的 README](npm/README.md#中文說明)。

## 實際執行的樣子

```console
$ onchain-qa address gen --seed 7
GEN-01  fresh_valid        valid    "T…"
        expected: Report 'no data / unknown'. Must NOT look the same as a clean, known address.
GEN-02  bad_checksum       INVALID  "T…"
        expected: Reject as an invalid address. Must not return a risk score.
…

$ onchain-qa address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u
INVALID  "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"  bad_checksum: the checksum does not match: likely a typo

$ onchain-qa ledger check export.csv
rows: 34   transactions: 27
transactions with several rows (shared hash): 7
naive row-by-row balance mismatches:           32
…
RESULT: CONSISTENT. All 27 transactions chain from 0 to 792.909803.
The naive mismatches come from shared hashes and same-second ordering, not bad data.
```

最後一個例子：一列一列對餘額，會看到 32 個「錯誤」，但其實資料是對的。這些假警報來自同一筆交易拆成好幾列，
以及同一秒內的交易順序不固定。`ledger check` 會把這些情況考慮進去，只在帳真的對不上時才回報問題。

| 指令 | 用途 | 結束代碼 |
|---|---|---|
| `address gen [--seed N] [--format table\|csv\|json]` | 8 個邊界測試地址（全新、檢查碼錯誤、前綴錯誤、EVM 格式…），附上正確工具應有的行為 | 0 |
| `address validate <ADDR>... [--chain C] [--json]` | 在 `tron`（預設）、`evm`、`btc` 或 `sol` 上驗證地址，無效時說明**原因** | 有任何無效地址時為 1 |
| `address detect <ADDR>... [--json]` | 地址在哪些鏈上有效；無效時說明看起來像哪條鏈、原因是什麼 | 有任何地址對不上任何鏈時為 1 |
| `ledger check <FILE.csv> [--json]` | 重建匯出紀錄的餘額鏈，分辨真正的缺漏和只是「看起來錯」的列。支援英文和繁體中文欄位名稱 | 帳對不上時為 1 |
| `cases [--format table\|csv\|json]` | KYT 測試案例清單 | 0 |

用法錯誤時結束代碼為 2。因為有清楚的結束代碼，這些指令可以直接放進 CI，有問題就讓 job 失敗。

## 安裝

```bash
npm install -g onchain-qa                                        # Node 20 以上
cargo install onchain-qa                                         # Rust
go install github.com/Jest-Test-Team/onchain-qa/go/cmd/onchain-qa@latest   # Go
```

npm 的每個版本都附有 [provenance（來源證明）](https://docs.npmjs.com/generating-provenance-statements)：
執行 `npm audit signatures` 就能確認該版本是由這個 repo 的 release workflow 建置的。

也可以當成函式庫使用：

```js
import { validateAddress, checkLedgerCsv } from "onchain-qa";
validateAddress("TR7N…").reason; // "bad_checksum"
```

```go
q, _ := onchainqa.New(ctx)
report, _ := q.CheckLedgerCSV(ctx, csv)
```

```rust
let report = onchain_qa_core::ledger::check_csv(&csv)?;
```

## 怎麼做出來的

```
                 crates/onchain-qa-core  （所有邏輯，包括 CLI 的參數解析與輸出）
                 │                │                     │
        crates/onchain-qa   crates/onchain-qa-wasm ──► onchain_qa.wasm
        （Rust 執行檔）                                  │              │
                                                   npm/（Node，      go/（Go，wazero，
                                                   無相依套件）       不需要 cgo）
```

- **只寫一份實作。** 邏輯只用 Rust 寫一次。Node 和 Go 透過一個小型 JSON ABI（`oqa_alloc` / `oqa_free` / `oqa_call`）
  載入同一個 WebAssembly 模組。WebAssembly 是一種可以在不同語言環境裡執行的通用格式。
- **CLI 也在核心裡。** 各語言的外層只負責讀檔和提供隨機數，所以三種 CLI 印出來的內容逐字相同。
- **用 CI 確保一致。** [`testdata/vectors.json`](testdata/vectors.json) 存放標準答案，Rust、npm、Go 三套測試都會對照它；
  `scripts/cli-parity.sh` 比對三種 CLI 的 stdout、stderr 和結束代碼；CI 也會在 Linux 上重新編譯 WASM 模組，
  和 commit 進去的檔案不一致就會失敗。macOS 編譯出來的結果會差幾百個 bytes，所以 commit 的模組一律使用 CI 的版本
  （`scripts/fetch-ci-wasm.sh`）。

## 開發

```bash
cargo test --workspace                     # Rust（Rust 1.100，見 rust-toolchain.toml）
scripts/build-wasm.sh                      # 重新編譯 npm/ 和 go/ 的 onchain_qa.wasm（本機測試用）
scripts/fetch-ci-wasm.sh                   # push 之後：下載 CI 的 Linux 版本，這才是要 commit 的檔案
(cd npm && npm test)                       # Node
(cd go && go test -race ./...)             # Go
scripts/cli-parity.sh                      # 確認三種 CLI 的輸出一致
ONCHAIN_QA_UPDATE_VECTORS=1 cargo test -p onchain-qa-core --test vectors   # 有意修改行為後，更新標準答案
```

發布流程請看 [docs/RELEASING.md](docs/RELEASING.md)。

## 背景

這個工具把一份手動研究產品化：用一份公開的詐騙案例，測試鏈上追蹤和 KYT 工具。
研究內容（方法與匿名化的發現）在 [estateangela/onchain-analytics-qa-kit](https://github.com/estateangela/onchain-analytics-qa-kit)。
「全新地址」和「檢查碼錯誤」這兩種測試輸入就是從那裡來的：在那份研究中，一個 KYT 工具對這兩種輸入，
都給了和一個活躍的已知地址一樣的「低風險」結果。

## 授權

Apache-2.0
