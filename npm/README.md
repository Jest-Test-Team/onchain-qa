# onchain-qa

[![npm](https://img.shields.io/npm/v/onchain-qa)](https://www.npmjs.com/package/onchain-qa)
[![ci](https://github.com/Jest-Test-Team/onchain-qa/actions/workflows/ci.yml/badge.svg)](https://github.com/Jest-Test-Team/onchain-qa/actions/workflows/ci.yml)
[![license](https://img.shields.io/npm/l/onchain-qa)](LICENSE)

**English** | [中文說明](#中文說明)

A test kit for checking whether crypto risk-checking tools give correct answers. Node.js 20+, no dependencies.

## What problem does this solve?

When an exchange or a bank receives crypto, it pastes the sender's wallet address into a **KYT tool**
(Know Your Transaction). The tool answers something like "low risk" or "high risk: linked to a scam".
Think of it as a credit check for wallet addresses.

That answer decides what happens to real money:

- a wrong **"low risk"** lets stolen funds through;
- a wrong **"high risk"** freezes an honest customer's account.

But nobody outside the vendor can see how these tools work inside. So how do you test one?
The same way you grade an exam: **ask questions whose answers you already know**, and compare.

This package gives you those questions, the correct answers, and checks for the results.

### A real example

In a [study of three KYT tools](https://github.com/estateangela/onchain-analytics-qa-kit), one tool gave
the same answer, *"low risk, score 100"*, to all three of these:

| What was entered | The correct answer |
|---|---|
| A real, active address of a known service | its real risk |
| A brand-new address that has never been used | "no data": the tool knows nothing about it |
| An address with a typo in it | "invalid address": it does not exist |

Three different situations, one identical answer. A compliance officer would read "low risk" in all three
cases. `onchain-qa address gen` produces exactly these kinds of inputs, so you can catch this in your own
testing.

## What is in the kit

| Command | What it does | When to use it |
|---|---|---|
| `address gen` | Makes 8 tricky test addresses (brand new, typo, wrong network, lowercased, extra spaces, …) and says what a correct tool should answer for each | Testing a KYT tool or any screen that takes an address |
| `address validate` | Checks whether an address is valid on TRON, an EVM chain, Bitcoin or Solana, and if not, says **why** | Checking test data, or input to your own product |
| `address detect` | Says which chain an address belongs to; for a typo, which chain it looks like and what is wrong | Routing an address to the right tool, or a "which chain is this?" check |
| `ledger check` | Checks a transaction history exported from a tracing tool: does each row's balance follow from the previous one? | Before you trust an exported report, for example as evidence |
| `cases` | A checklist of 13 test cases for KYT tools, each with the expected behaviour and why it matters | Planning a test round or a vendor evaluation |

Validation and detection cover TRON, EVM chains (Ethereum, BNB Smart Chain, Polygon, …), Bitcoin and
Solana. `address gen` makes TRON inputs: TRON is where most USDT transfers, and many scams, happen.

## Install and try it

```bash
npm install -g onchain-qa

onchain-qa address gen --seed 7
onchain-qa address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u
onchain-qa ledger check - < export.csv
onchain-qa cases
```

Or as a library: `npm install onchain-qa` (see [Library](#library)).

Every command exits with **0** when everything is fine, **1** when it found a problem (an invalid address,
an inconsistent ledger) and **2** on a usage error, so it can fail a CI job by itself.

## Commands in detail

### `address gen`: tricky test addresses

```console
$ onchain-qa address gen --seed 7
GEN-01  fresh_valid        valid    "TGueHzDz3HaJcUGkPFntDTKfpQom1MB4wX"
        expected: Report 'no data / unknown'. Must NOT look the same as a clean, known address.
GEN-02  bad_checksum       INVALID  "TGueHzDz3HaJcUGkPFntDTKfpQom1MB4w2"
        expected: Reject as an invalid address. Must not return a risk score.
GEN-03  wrong_prefix       INVALID  "TgFFH6XGkU3BRuQqQg8ChabTSv4hm9X1op"
        expected: Reject: valid base58check, but not a TRON mainnet address.
…
GEN-07  evm_format         INVALID  "0x4c1c5448567396fc279eb52216d038bc7d069032"
        expected: Reject on a TRON query, or ask for the chain. Must not score it as a TRON address.
```

Paste each address into the tool you are testing and compare its answer with the `expected` line.

Without `--seed`, every run makes a new random address, so the "brand new" one has truly never been seen
on the blockchain. With `--seed`, you get the same addresses every time, which is what you want in
automated tests. `--format csv` or `--format json` gives output for a spreadsheet or a script.

### `address validate`: is this address real, and if not, why?

```console
$ onchain-qa address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u
INVALID  "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"  bad_checksum: the checksum does not match: likely a typo

$ onchain-qa address validate --chain evm 0xdac17f958d2ee523a2206206994597c13d831ec7
valid    "0xdac17f958d2ee523a2206206994597c13d831ec7"  note: no EIP-55 checksum (all one case): a typo would not be detected
```

`--chain` is `tron` (the default), `evm`, `btc` or `sol`.

| Reason | Meaning |
|---|---|
| `empty` | nothing was entered |
| `whitespace` | spaces or line breaks around the address |
| `not_base58` | contains a character addresses never use, such as `0`, `O`, `I` or `l` |
| `not_hex` | EVM: contains a character that is not `0-9` or `a-f` |
| `not_bech32` | Bitcoin `bc1…`: contains a character bech32 never uses, such as `b`, `i`, `o` or `1` |
| `mixed_case` | Bitcoin `bc1…`: mixes upper and lower case, which is not allowed |
| `bad_length` | too short or too long |
| `wrong_prefix` | well-formed, but not for this chain's main network (EVM: missing `0x`) |
| `wrong_network` | Bitcoin: a testnet address |
| `wrong_variant` | Bitcoin: a Taproot address encoded the old way (Bech32 instead of Bech32m) |
| `bad_checksum` | the built-in check digits do not match: almost always a typo |

Not every chain can catch typos. An EVM address written all in one case has no checksum, and
Solana addresses never have one, so a typo there gives another valid address. Valid results say so
in a `note`.

### `address detect`: which chain is this?

```console
$ onchain-qa address detect 0xdAC17F958D2ee523a2206206994597C13D831ec7 TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u
evm      "0xdAC17F958D2ee523a2206206994597C13D831ec7"
         note: the same address exists on every EVM chain (Ethereum, BNB Smart Chain, Polygon, …): the address alone does not say which
unknown  "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"
         looks like tron: bad_checksum: the checksum does not match: likely a typo
```

An address valid on no chain is not just "unknown": `detect` says which chain it looks like and what
is wrong with it, so a typo is reported as a typo. Exit code 1 if any address matches no chain.

### `ledger check`: does this exported history add up?

Tracing tools let you export an address's transactions as a spreadsheet, with a "balance after" column.
Checking that column row by row often shows errors that are not real:

- one transaction can appear as several rows (a payment plus its fee), all showing the final balance;
- transactions in the same second are not always listed in the order they happened.

`ledger check` groups rows by transaction and tries every valid order. It reports a problem only when
**no** order makes the balances add up, which means something is really wrong: a missing transfer,
a wrong amount, or a filter that hid some tokens.

```console
$ onchain-qa ledger check - < export.csv
rows: 5   transactions: 4
transactions with several rows (shared hash): 1
timestamps shared by several transactions:    0
naive row-by-row balance mismatches:           3
  line 5 (2026-01-01 10:05:00): expected 130, file says 180
  …

RESULT: INCONSISTENT. Placed 1 of 4 transactions from opening balance 0; stuck at balance 100.
Likely causes: a missing transfer, a wrong amount, or a token filter on the export.
```

The CSV needs five columns. English and Traditional Chinese headers both work:

| Column | Accepted headers |
|---|---|
| transaction id | `tx_hash`, `hash`, `txid`, `交易哈希`, `交易雜湊` |
| time | `time`, `timestamp`, `time_utc`, `交易時間`, `時間` |
| direction | `direction`, `flow`, `流向`, `方向` (values `in`/`out`, `流入`/`流出`, `收入`/`支出`) |
| amount | `amount`, `value`, `交易金額`, `金額` |
| balance after | `balance_after`, `balance`, `交易後餘額`, `餘額` |

### `cases`: a KYT test checklist

```console
$ onchain-qa cases
KYT-01  [coverage]  An address with a public scam report
        expected: Flagged with a fraud/scam category, or elevated risk with that reason shown
KYT-02  [propagation]  An address one hop downstream of KYT-01
        expected: Risk shows exposure to KYT-01 and names it as the source
…
```

13 cases covering whether known scams are flagged, how risk spreads to the next address, mixed funds,
exchange addresses, tools that label the same address differently, never-used addresses, invalid input,
whether the same question gets the same answer twice, and how filters change the result.
`--format csv` opens directly in a spreadsheet.

## Library

```js
import { validateAddress, detectChain, generateInputs, checkLedgerCsv, kytCases } from "onchain-qa";
import { readFileSync } from "node:fs";

validateAddress("TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u");
// { input: "TR7N…", valid: false, reason: "bad_checksum",
//   message: "the checksum does not match: likely a typo" }

validateAddress("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", { chain: "btc" }).valid; // true

detectChain("0xdAC17F958D2ee523a2206206994597C13D831ec7").matches;
// [{ chain: "evm", note: "the same address exists on every EVM chain …" }]

const inputs = generateInputs({ seed: 7 }); // 8 test addresses with the expected answer for each

const report = checkLedgerCsv(readFileSync("export.csv", "utf8"));
if (!report.consistent) console.log(`stuck at ${report.reached} after ${report.placed} transactions`);

kytCases().length; // 13
```

| Export | Returns |
|---|---|
| `validateAddress(address, { chain? })` | `Validation`: `valid`, `reason` and `message` when invalid, `note` when valid with a caveat |
| `detectChain(address)` | `Detection`: `matches` (chains it is valid on), and `likely` when it matches none |
| `generateInputs({ seed? })` | `GenCase[]`: 8 test inputs with expected behaviour |
| `checkLedgerCsv(csv)` | `LedgerReport`: `consistent`, `placed`, `reached`, `naive_mismatches`, … |
| `kytCases()` | `KytCase[]`: `id`, `area`, `input`, `how_to_obtain`, `expected`, `why` |
| `runCli(args, { inputProvider?, random? })` | `{ stdout, stderr, exit }`: the CLI without a process (`readFile` remains a compatibility alias) |
| `version()` | Version of the bundled core |
| `OnchainQaError` | Thrown on bad input; carries a `code` such as `no_rows` |

All functions are synchronous. TypeScript types are included.

## How it is built, and what is in the package

The logic is written once in Rust and compiled to **WebAssembly**, a portable format that runs inside
Node.js. The same core is also published as a Rust crate and a Go module, and CI checks that all three give
byte-identical results.

| File | Contents |
|---|---|
| `index.js`, `index.d.ts` | The JavaScript wrapper and its types |
| `bin/onchain-qa.js` | The command-line entry point |
| `wasm-data.js` | The Rust core, built from [`crates/`](https://github.com/Jest-Test-Team/onchain-qa/tree/main/crates), embedded as base64 |

The WebAssembly module imports nothing from the host, so it has no file system, network or clock access.
The package never imports `node:fs`: the module is embedded, and `ledger check` takes its CSV on stdin
(`onchain-qa ledger check - < export.csv`). CI rebuilds the `.wasm` from source on every push and fails if
the committed bytes (or the embedded copy) differ. Releases are published from GitHub Actions with
[provenance](https://docs.npmjs.com/generating-provenance-statements).

## Links

- [Source, Rust crate and Go module](https://github.com/Jest-Test-Team/onchain-qa)
- [The study behind it](https://github.com/estateangela/onchain-analytics-qa-kit): method and anonymised
  findings from testing KYT tools on a public scam report
- [Issues](https://github.com/Jest-Test-Team/onchain-qa/issues)

---

## 中文說明

[English](#onchain-qa) | **中文**

一套用來檢查「加密貨幣風險檢查工具」答案對不對的測試工具包。支援 Node.js 20 以上，沒有任何相依套件。

### 這個工具在解決什麼問題？

交易所或銀行收到加密貨幣時，會把對方的錢包地址貼進 **KYT 工具**（Know Your Transaction，交易風險檢查）。
工具會回答類似「低風險」或「高風險：和詐騙有關」這樣的結果。可以把它想成**錢包地址的信用檢查**。

這個答案決定了真實的錢會怎麼處理：

- 誤判成**「低風險」**，詐騙的錢就會被放行；
- 誤判成**「高風險」**，無辜客戶的帳戶就會被凍結。

但是除了廠商自己，沒有人看得到這些工具內部怎麼運作。那要怎麼測試它？
方法就跟改考卷一樣：**拿已經知道正確答案的題目去問它**，再對答案。

這個工具包提供的就是：題目、正確答案，以及檢查結果的工具。

### 真實案例

在一份[針對三個 KYT 工具的研究](https://github.com/estateangela/onchain-analytics-qa-kit)中，
其中一個工具對下面三種輸入，都給了一模一樣的答案：*「低風險，100 分」*。

| 輸入了什麼 | 正確答案應該是 |
|---|---|
| 一個真實、活躍、已知服務的地址 | 它真正的風險 |
| 一個全新、從來沒用過的地址 | 「沒有資料」：工具對它一無所知 |
| 一個打錯字的地址 | 「無效地址」：這個地址根本不存在 |

三種完全不同的情況，卻是同一個答案。法遵人員看到的三次都是「低風險」。
`onchain-qa address gen` 產生的就是這類測試輸入，讓你在自己的測試裡抓到這種問題。

### 工具包裡有什麼

| 指令 | 做什麼 | 什麼時候用 |
|---|---|---|
| `address gen` | 產生 8 個「刁鑽」的測試地址（全新的、打錯字的、別條鏈的、變小寫的、前後多空白的…），並說明正確的工具應該怎麼回答 | 測試 KYT 工具，或任何需要輸入地址的畫面 |
| `address validate` | 檢查 TRON、EVM 鏈、比特幣或 Solana 的地址是否有效；無效時告訴你**為什麼** | 檢查測試資料，或驗證自家產品的輸入 |
| `address detect` | 判斷地址屬於哪條鏈；打錯字時，說明它看起來像哪條鏈、錯在哪裡 | 把地址交給正確的工具查詢，或回答「這是哪條鏈？」 |
| `ledger check` | 檢查從追蹤工具匯出的交易紀錄：每一列的餘額，是否都能從上一筆推算出來？ | 在相信一份匯出報表之前，例如要拿去當證據時 |
| `cases` | 13 個 KYT 工具測試案例的清單，每個都附上預期行為和原因 | 規劃一輪測試，或評估要採購哪家工具 |

地址驗證和鏈種辨識支援 TRON、EVM 鏈（以太坊、BNB Smart Chain、Polygon…）、比特幣和 Solana。
`address gen` 目前產生 TRON 的測試輸入，因為 TRON 是大部分 USDT 轉帳（也是很多詐騙）發生的區塊鏈。

### 安裝與試用

```bash
npm install -g onchain-qa

onchain-qa address gen --seed 7                                 # 產生測試地址
onchain-qa address validate TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u  # 檢查地址
onchain-qa ledger check - < export.csv                          # 檢查匯出的交易紀錄（從 stdin 讀入）
onchain-qa cases                                                # 列出測試案例
```

也可以當成函式庫使用：`npm install onchain-qa`（見上方 [Library](#library)）。

每個指令在**一切正常時回傳 0**，**發現問題時回傳 1**（無效地址、對不上的帳），**用法錯誤時回傳 2**。
所以可以直接放進 CI，有問題就讓 job 失敗。

### `address gen`：刁鑽的測試地址

輸出範例請看上方英文版。把每個地址貼進你要測試的工具，再和 `expected` 那一行比對。

- **不加 `--seed`**：每次都產生新的隨機地址，所以「全新地址」真的從來沒在鏈上出現過。
- **加 `--seed`**：每次產生的地址都一樣，適合自動化測試。
- `--format csv` 或 `--format json` 可以輸出成試算表或程式能讀的格式。

### `address validate`：這個地址是真的嗎？不是的話，為什麼？

用 `--chain` 指定鏈：`tron`（預設）、`evm`、`btc` 或 `sol`。

| 原因 | 意思 |
|---|---|
| `empty` | 什麼都沒輸入 |
| `whitespace` | 地址前後有空白或換行 |
| `not_base58` | 含有地址不會用到的字元，例如 `0`、`O`、`I`、`l` |
| `not_hex` | EVM：含有 `0-9`、`a-f` 以外的字元 |
| `not_bech32` | 比特幣 `bc1…`：含有 bech32 不會用到的字元，例如 `b`、`i`、`o`、`1` |
| `mixed_case` | 比特幣 `bc1…`：大小寫混用，這是不允許的 |
| `bad_length` | 太短或太長 |
| `wrong_prefix` | 格式正確，但不是這條鏈主網的地址（EVM：少了 `0x`） |
| `wrong_network` | 比特幣：測試網的地址 |
| `wrong_variant` | 比特幣：Taproot 地址用了舊的編碼方式（Bech32，應該是 Bech32m） |
| `bad_checksum` | 地址內建的檢查碼對不上：幾乎都是打錯字 |

不是每條鏈都抓得到打錯字。EVM 地址如果全部大寫或全部小寫，就沒有檢查碼；Solana 地址則完全沒有檢查碼，
打錯一個字通常會變成另一個「有效」的地址。這些情況會在有效結果的 `note` 欄位提醒你。

### `address detect`：這是哪條鏈的地址？

輸出範例請看上方英文版。

在任何鏈上都無效的地址，不會只顯示「unknown」：`detect` 會說明它**看起來像哪條鏈、錯在哪裡**，
所以打錯字會被當成打錯字回報。只要有任何地址對不上任何鏈，結束代碼就是 1。

注意：**EVM 地址在以太坊、BSC、Polygon 等所有 EVM 鏈上都長得一樣**，光看地址無法判斷是哪一條，結果會特別註明。

### `ledger check`：這份匯出的紀錄，帳對得起來嗎？

追蹤工具可以把一個地址的交易紀錄匯出成試算表，裡面有一欄「交易後餘額」。
一列一列對這欄，常常會看到其實不是錯誤的「錯誤」：

- 一筆交易可能拆成好幾列（例如一筆付款加一筆手續費），每一列都顯示整筆交易完成後的餘額；
- 同一秒內的交易，列出來的順序不一定是實際發生的順序。

`ledger check` 會把同一筆交易的列合在一起，並嘗試所有可能的順序。**只有在怎麼排都對不上時**才回報問題，
這代表資料真的有錯：少了一筆轉帳、金額錯了，或匯出時有些代幣被篩掉了。

CSV 需要五個欄位，英文或繁體中文的欄位名稱都可以：

| 欄位 | 可用的欄位名稱 |
|---|---|
| 交易編號 | `tx_hash`、`hash`、`txid`、`交易哈希`、`交易雜湊` |
| 時間 | `time`、`timestamp`、`time_utc`、`交易時間`、`時間` |
| 方向 | `direction`、`flow`、`流向`、`方向`（值為 `in`/`out`、`流入`/`流出`、`收入`/`支出`） |
| 金額 | `amount`、`value`、`交易金額`、`金額` |
| 交易後餘額 | `balance_after`、`balance`、`交易後餘額`、`餘額` |

### `cases`：KYT 測試清單

13 個測試案例，涵蓋：已知的詐騙地址有沒有被標出來、風險會不會傳到下一個地址、混在一起的資金怎麼算、
交易所地址、不同工具對同一地址標籤不一致、從沒用過的地址、無效輸入、同樣的問題問兩次答案是否一樣，
以及篩選條件如何影響結果。`--format csv` 可以直接用試算表打開。

### 怎麼做出來的？套件裡有什麼？

核心邏輯只用 Rust 寫一次，再編譯成 **WebAssembly**（一種可以在 Node.js 裡執行的通用格式）。
同一份核心也發布成 Rust crate 和 Go module，CI 會確認三種版本的輸出逐字相同。

| 檔案 | 內容 |
|---|---|
| `index.js`、`index.d.ts` | JavaScript 包裝層和型別定義 |
| `bin/onchain-qa.js` | 命令列工具的進入點 |
| `wasm-data.js` | 以 base64 內嵌，從 [`crates/`](https://github.com/Jest-Test-Team/onchain-qa/tree/main/crates) 原始碼編譯出來的 Rust 核心 |

WebAssembly 模組不會從系統匯入任何東西，所以**碰不到檔案系統、網路或時鐘**。
此套件不會匯入 `node:fs`：WebAssembly 模組已內嵌，`ledger check` 的 CSV 改由 stdin 讀入（`onchain-qa ledger check - < export.csv`）。
CI 每次 push 都會從原始碼重新編譯 `.wasm`，和 commit 進去的檔案不一致就會失敗。
每個版本都由 GitHub Actions 發布，並附上 [provenance（來源證明）](https://docs.npmjs.com/generating-provenance-statements)。

### 相關連結

- [原始碼、Rust crate 與 Go module](https://github.com/Jest-Test-Team/onchain-qa)
- [背後的研究](https://github.com/estateangela/onchain-analytics-qa-kit)：用一份公開詐騙案例測試 KYT 工具的方法與（匿名化的）發現
- [回報問題](https://github.com/Jest-Test-Team/onchain-qa/issues)

## License

[Apache-2.0](LICENSE)
