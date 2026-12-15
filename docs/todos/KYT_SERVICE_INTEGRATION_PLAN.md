# Real KYT Service Integration Plan / 真實 KYT 服務整合計畫

Status: proposed / 提案中  
Last researched: 2026-12-15  
Scope: BCS BlockChain Security, Chainalysis, TRM Labs, Elliptic, Crystal Intelligence,
AMLBot, Merkle Science, Scorechain, Coinfirm/Lukka, and Sardine.

This document is an engineering and procurement plan, not an endorsement of any provider and not
legal advice. Product coverage, API contracts, licensing, and data-residency terms must be confirmed
with each vendor before implementation.

本文件是工程與採購計畫，不代表對任何供應商的背書，也不是法律意見。實作前必須向各供應商確認
最新的產品涵蓋範圍、API 合約、授權與資料落地條款。

---

## 1. English plan

### 1.1 Goal and non-goals

The goal is to make `onchain-qa` a repeatable black-box QA harness for commercial KYT services. It
should submit the same controlled wallet and transaction cases to multiple providers, preserve each
provider's evidence, normalize only the fields that are genuinely comparable, and evaluate the
results against the existing KYT oracle.

The first release must support:

- point-in-time wallet/address screening;
- transaction screening where the provider and selected chain support it;
- asynchronous jobs and webhooks where synchronous screening is not appropriate;
- continuous-monitoring lifecycle tests (subscribe, change, alert, unsubscribe);
- evidence capture for reproducibility and audit;
- side-by-side comparison without declaring one provider's score scale canonical.

It must not:

- make autonomous allow/block/freeze decisions;
- treat `unknown`, `no data`, or `not covered` as `low risk`;
- ship vendor credentials in source, fixtures, npm, Go, Rust crates, WASM, logs, or reports;
- scrape a vendor UI when an authorized API or export is required;
- upload private customer wallets or personally identifiable information in the default test suite;
- promise that every provider supports every chain, asset, risk category, or historical date.

### 1.2 Preserve the current architecture

The existing `onchain-qa-core` is deterministic and is shared byte-for-byte through Rust, npm/WASM,
and Go/WASM. Live network calls would break that property. Keep provider I/O outside the core:

```text
                         vendor APIs / webhooks
                                  ▲
                                  │ HTTPS
                    crates/onchain-qa-live (new, native-only)
                    ├── auth, retries, rate limits
                    ├── provider adapters
                    ├── webhook receiver/replay
                    └── encrypted raw evidence
                                  │ normalized JSON
                                  ▼
                    crates/onchain-qa-core (deterministic)
                    ├── schema validation
                    ├── taxonomy mapping
                    ├── KYT oracle evaluation
                    └── comparison/report model
                       │             │             │
                     Rust         npm/WASM       Go/WASM
```

Proposed repository additions:

```text
crates/onchain-qa-live/             # opt-in native CLI; never compiled to WASM
  src/providers/                    # one adapter per contracted provider
  src/webhooks/                     # signature validation and replay protection
schemas/
  kyt-query.v1.schema.json
  kyt-observation.v1.schema.json
  kyt-comparison.v1.schema.json
taxonomy/
  risk-categories.v1.json
  providers/<provider>.v1.json      # versioned, reviewed mappings
testdata/providers/
  contract/<provider>/              # redacted/licensed response fixtures
  scenarios/                        # provider-neutral test inputs and expectations
docs/providers/
  <provider>.md                     # setup, scopes, rate limits, known semantics
```

Do not add live provider commands to the shared `cli.run` interface. Add an explicit binary such as
`onchain-qa-live`, so installing or importing the current packages never initiates network traffic.

### 1.3 Canonical query and observation model

Define a versioned provider contract before writing any adapter.

`KytQuery` should contain:

- stable test/correlation ID, provider, environment, and requested operation;
- chain/network, asset/token contract, address or transaction hash, and direction;
- transaction amount and timestamp only when required by that provider's method;
- customer reference as a pseudonymous test ID, never an email or real customer ID;
- policy profile and requested depth/filters;
- idempotency key and an absolute deadline.

`KytObservation` should preserve:

- provider request, analysis, screening, alert, and case IDs;
- request time, completion time, provider observation time, time zone, and latency;
- outcome: `invalid_input`, `unknown`, `known`, `partial`, `unsupported`, `error`;
- the raw score, its documented range/direction, raw band, and provider rule version;
- normalized display band only after an explicit versioned mapping;
- entity labels, categories, sanctions/watchlist matches, and attribution confidence;
- direct and indirect exposure separately, including percentage/value, direction, and hop count;
- behavioral indicators and the exact rules/thresholds triggered;
- chain/asset coverage warnings and missing/nullable fields;
- immutable hash and encrypted location of the raw response;
- adapter version, taxonomy version, and any lossy-normalization warnings.

Rules for normalization:

1. Preserve raw responses; normalized output is an index, not a replacement.
2. Never compare raw numbers until score direction and range are known. A `10` can mean different
   things across vendors.
3. Keep `unknown`, `no rule triggered`, `zero risk score`, and `unsupported` distinct.
4. Keep direct counterparty exposure separate from multi-hop exposure.
5. Map categories many-to-many and retain the original label.
6. Make every taxonomy change reviewable and versioned; never silently rewrite historical results.
7. Treat provider labels as claims with source and time, not permanent ground truth.

### 1.4 Provider integration matrix

| Provider | Initial integration surface | Best first tests | Procurement/API questions |
|---|---|---|---|
| **BCS BlockChain Security** | On-Chain Intelligence API for address scores, labels, blacklist/whitelist matches, transaction risk, direct/indirect fund-flow relationships; PangoLink remains an analyst escalation path | TRON address validity, scam label coverage, direct/indirect exposure, multi-chain trace hand-off | Obtain API documentation and sandbox access; confirm TRON/TRC-20 method, auth, rate limits, response versioning, webhook support, evidence retention, Taiwan/other deployment options |
| **Chainalysis** | KYT API for incoming/outgoing transfers, alerts, rules, direct/indirect exposure; Reactor/investigation link as escalation | transaction-direction consistency, configurable threshold behavior, behavioral alerts, KYT-to-investigation evidence link | Confirm current API version, sandbox, supported networks/tokens, alert/webhook delivery, historical/rescreen behavior, API data use and retention |
| **TRM Labs** | Wallet Screening API, Transaction Monitoring, Forensics links; optionally evaluate TRM MCP separately from the deterministic API path | sanctions and category exposure, hop/path evidence, score changes, transaction alerts | Confirm API schemas and entitlements, indirect-path fields, webhook/polling model, environment/residency, and whether MCP actions can mutate alerts or cases |
| **Elliptic** | AML API synchronous endpoint for low-volume tests; batch endpoint plus completion webhooks for scale; wallet/transaction analysis retrieval | synchronous vs asynchronous parity, contribution percentages, direct vs indirect values, risk-rule evidence, webhook integrity | Obtain keys/workspace scopes; confirm rate limits, batch partial errors, rescreen source, webhook signing/CloudEvents contract, supported holistic/TRON subjects |
| **Crystal Intelligence** | Monitor/Risk Check or Expert API for wallet and transaction screening; Expert/graph tools for investigations | risk score plus counterparty breakdown, sanctions/scam exposure, alert-to-investigation trace | Confirm current public/private API contract, sandbox, TRON and token coverage, rule configuration, alert delivery, report/export licensing |
| **AMLBot** | Address/transaction checks plus monitoring subscribe/unsubscribe and webhook notifications | unknown vs low risk, category signal breakdown, threshold crossing, blacklisting and webhook lifecycle | Confirm production endpoint/auth beyond published examples, nonce/replay rules, signature scheme, supported assets, data source/version, rate limits, and webhook authentication/IP policy |
| **Merkle Science** | Wallet/transaction screening API; monitoring and Investigations API for enriched attribution and trace workflows | behavioral vs source-of-funds rules, direct/indirect exposure, custom attribution override, continuous changes | Confirm Compass and Investigations entitlements, dedicated-instance URL, coverage, auth, case/watchlist API, webhook contract, retention/residency |
| **Scorechain** | Developer API for wallet/transaction screening and monitoring; investigation/case hand-off | score-direction handling, sanctions lists, multi-hop exposure, configurable scenarios, TRON/stablecoin reports | Confirm score/range semantics per endpoint, sandbox, API docs, supported chains/assets, rule versioning, EU hosting, webhook and case APIs |
| **Coinfirm / Lukka** | AML Platform API, Score API, Transaction API, monitoring, risk reports, Investigator | address vs transaction report consistency, TRON coverage, score/indicator evidence, monitoring change alerts | Coinfirm was acquired by Lukka: confirm current contracting entity, roadmap, API/version ownership, sandbox, SLAs, data licensing and migration guarantees before coding |
| **Sardine** | Crypto wallet screening and continuous crypto monitoring inside broader fraud/AML workflows; customer/device/identity context is optional enrichment | wallet risk changes, false-positive reduction, relationship between on-chain and customer/device signals, rule outcomes | Establish whether results are native or sourced from a downstream blockchain provider, data lineage and permitted comparison, API schemas, coverage, decision/workflow side effects, retention and residency |

The matrix is a discovery baseline, not a claim of contractual entitlement. Some documentation and
endpoints are available only after sales onboarding.

### 1.5 Adapter contract

Every provider adapter should implement the same small state machine:

```text
capabilities() -> ProviderCapabilities
validate(query) -> validation result (no network)
submit(query) -> completed observation | pending job
poll(job) -> completed observation | pending job
subscribe(query) -> subscription ID              # optional capability
unsubscribe(subscription ID)                     # optional capability
verify_webhook(headers, body) -> verified event  # optional capability
normalize(raw) -> KytObservation
health() -> authentication/entitlement/status summary
```

Capability discovery must be explicit. An adapter returns `unsupported`, not a fabricated clean
result, when a method, chain, token, direction, depth, webhook, or monitoring feature is unavailable.

HTTP behavior:

- strict connect/read/overall deadlines and bounded response bodies;
- exponential backoff with jitter for `429` and eligible `5xx` responses only;
- respect `Retry-After`; do not retry validation/auth failures blindly;
- idempotency keys for creates/submissions where supported;
- provider-specific concurrency and rate budgets;
- redact authorization headers, query secrets, customer references, addresses when configured, and
  raw response bodies from normal logs;
- TLS verification always on; proxy and custom CA settings must be explicit;
- circuit breaker and a provider-neutral `degraded` state so outages never become `low risk`.

### 1.6 Security, privacy, and compliance gates

Before connecting a provider:

- approve a DPA, permitted-use terms, retention/deletion, subprocessor list, breach notification,
  data location, and cross-border transfer position;
- document whether wallet addresses and transaction hashes are considered personal data in the
  relevant jurisdictions;
- use separate sandbox and production tenants, least-privilege API scopes, and per-provider secrets;
- retrieve secrets at runtime from CI/OIDC-backed secret storage or an enterprise vault;
- rotate keys and test revocation; never accept credentials on command-line arguments;
- encrypt raw evidence and maintain access logs, retention limits, and legal-hold behavior;
- verify webhook signatures before parsing, enforce timestamp windows and event-ID replay caches;
- require human approval for freeze/block/offboard, case mutation, SAR/STR filing, or provider label
  submission;
- threat-model SSRF, malicious/oversized provider payloads, CSV/formula injection, webhook spoofing,
  tenant mix-ups, and sensitive log leakage.

### 1.7 Test strategy

Use four layers:

1. **Pure core tests:** JSON schema, category mappings, unknown-vs-low invariants, score direction,
   comparison logic, and report rendering.
2. **Recorded contract tests:** redacted provider fixtures, response variants, nullable fields,
   pagination, partial results, `401/403/404/409/429/5xx`, and schema drift. Store fixtures only when
   the vendor license permits it.
3. **Sandbox tests:** synthetic/fresh addresses, invalid TRON cases generated by `onchain-qa`, vendor
   test vectors, idempotency, rate limits, polling, and signed webhook replay.
4. **Controlled live tests:** approved public addresses/transactions for the 13 existing KYT cases,
   scheduled manually or nightly with spend caps. Never run paid live calls on ordinary pull requests.

For every provider, add assertions for:

- `KYT-06` fresh valid address is unknown/no-data, not clean/low;
- `KYT-07` bad checksum is rejected before any billable API call;
- `KYT-08` wrong network prefix and `KYT-09` cross-chain format do not receive a misleading score;
- repeated `KYT-11` queries preserve timestamps and reveal model/data changes;
- wallet and transaction results in `KYT-12` do not silently contradict each other;
- direct and indirect exposure, percentage denominators, hop count, token filters, and direction are
  retained whenever the provider supplies them.

The runner must produce JSON plus a human report with three result types:

- **oracle pass/fail:** objective behavior such as rejecting an invalid checksum;
- **difference:** providers disagree, but no universal ground truth is asserted;
- **not comparable:** incompatible chain, product, score semantics, missing field, or entitlement.

### 1.8 Delivery phases and exit criteria

#### Phase 0 — governance and provider discovery

- Choose one pilot provider and obtain written sandbox/API authorization.
- Complete the procurement questions in the matrix.
- Approve the data classification, DPA, retention, and test-wallet policy.

Exit: credentials and contract terms exist for a non-production tenant; no code depends on assumed
or scraped private endpoints.

#### Phase 1 — provider-neutral contract

- Add the three schemas, taxonomy, fixtures policy, and redaction policy.
- Add deterministic core evaluation and report models.
- Publish sample observations for `unknown`, `invalid`, `known-risk`, `partial`, and `unsupported`.

Exit: Rust/npm/Go golden vectors produce byte-identical evaluation results; unknown can never map to
low risk; schema and taxonomy versions appear in every report.

#### Phase 2 — first live adapter

- Implement `onchain-qa-live` and one adapter (BCS is a strong local/TRON candidate; Elliptic is a
  strong public-documentation candidate; choose based on authorized sandbox access).
- Implement redacted debug logs, deadlines, retries, rate accounting, raw-response hashing, and
  encrypted evidence storage.
- Run all applicable existing KYT cases.

Exit: contract, sandbox, and controlled-live suites pass; errors/outages are distinguishable from
clean results; no secret or raw sensitive payload appears in logs or artifacts.

#### Phase 3 — adapter kit and second provider

- Extract reusable HTTP, authentication, polling, pagination, webhook, and taxonomy components.
- Integrate a second provider with meaningfully different semantics.
- Add differential reports and reviewer annotations.

Exit: adding the second provider requires no changes to the canonical schemas except backward-
compatible optional fields; semantic differences are represented rather than discarded.

#### Phase 4 — monitoring and operational workflows

- Implement subscriptions, rescreen events, signed webhooks, replay protection, and alert lifecycle.
- Test delayed/out-of-order/duplicate events and provider outages.
- Add optional case/investigation deep links; keep mutations human-approved.

Exit: subscription cleanup is reliable, duplicate events are idempotent, and every alert is traceable
to its query, raw evidence, taxonomy, and rule/model time.

#### Phase 5 — expand and production-harden

- Add providers in priority order based on jurisdiction, TRON coverage, cost, latency, explainability,
  and contract access—not name recognition alone.
- Add service-level dashboards for success, latency, throttling, schema drift, unknown rate, category
  drift, and spend.
- Run disaster recovery, key rotation, vendor outage, and data deletion exercises.

Exit: two-provider failover does not convert provider failure to low risk; audit exports reproduce a
decision from immutable evidence; compliance and security owners sign off.

### 1.9 Suggested pilot commands

These are target interfaces, not implemented commands:

```bash
# Validate locally before spending an API call.
onchain-qa-live validate --provider bcs --query testdata/providers/scenarios/kyt-07.json

# Run one provider and retain encrypted evidence.
onchain-qa-live screen --provider elliptic --query query.json --out run/elliptic.json

# Run only explicitly authorized providers with a cost ceiling.
onchain-qa-live matrix --providers bcs,trm --suite kyt --max-cost-usd 10 --out run/

# Compare normalized observations without flattening raw scores.
onchain-qa-live compare run/*/observation.json --format html --out report.html

# Replay a previously verified webhook without external network access.
onchain-qa-live webhook replay --provider amlbot --event fixtures/event.json
```

### 1.10 Definition of done

The integration program is complete only when:

- at least two contracted providers pass the common suite end-to-end;
- every named provider has a completed discovery record or an explicit `not integrating` decision;
- live clients remain outside the WASM/shared deterministic core;
- invalid inputs are rejected locally before billable calls;
- raw and normalized evidence are linked, immutable, versioned, and access-controlled;
- unknown/unsupported/error can never be reported as low risk;
- webhooks are authenticated and replay-safe;
- live tests have cost, rate, data-use, and environment guards;
- CI runs deterministic and contract tests, while paid live tests are separately authorized;
- security, compliance, legal/procurement, and engineering owners approve production use.

---

## 2. 繁體中文計畫

### 2.1 目標與非目標

目標是讓 `onchain-qa` 成為商用 KYT 服務可重複執行的黑箱 QA 工具：將同一批受控錢包與交易
案例送到不同供應商，保留各供應商的原始證據，只正規化真正可比較的欄位，並使用既有 KYT
測試準則評估結果。

第一版應支援：

- 單次錢包／地址風險篩查；
- 在供應商與鏈別支援時進行交易篩查；
- 不適合同步查詢時的非同步工作與 webhook；
- 持續監控生命週期測試（訂閱、風險變更、告警、取消訂閱）；
- 可重現、可稽核的證據保存；
- 不把任一供應商分數當成業界標準的並列比較。

不得：

- 自動做出允許、阻擋、凍結或終止客戶的決策；
- 將「未知」、「無資料」或「不支援」解讀成低風險；
- 將供應商憑證放進原始碼、fixture、npm、Go、Rust 套件、WASM、日誌或報告；
- 在應使用授權 API 或匯出功能時抓取供應商 UI；
- 在預設測試中上傳私人客戶錢包或可識別個人資料；
- 假設所有供應商都支援所有鏈、資產、風險分類與歷史日期。

### 2.2 保留目前架構

現有 `onchain-qa-core` 是確定性核心，並透過 Rust、npm/WASM 與 Go/WASM 產生逐位元一致結果。
即時網路呼叫會破壞此特性，因此供應商 I/O 必須放在核心之外：

- 新增原生限定的 `crates/onchain-qa-live`，負責 HTTPS、認證、限流、重試、供應商 adapter、
  webhook 與加密原始證據；
- `onchain-qa-core` 僅負責 schema 驗證、分類映射、KYT 準則評估與比較報告；
- 不把即時供應商命令加入共用 `cli.run`；使用明確的 `onchain-qa-live` 執行檔，確保安裝或
  import 現有套件時永遠不會自行連網；
- 採用英文計畫 1.2 節所列的 `schemas/`、`taxonomy/`、`testdata/providers/` 與
  `docs/providers/` 目錄配置。

### 2.3 共通查詢與觀測模型

先定義版本化合約，再寫 adapter。

`KytQuery` 應包含：穩定測試／關聯 ID、供應商與環境、操作類型、鏈與資產、地址或交易雜湊、
方向、必要時的金額與時間、假名化客戶參考值、政策設定、深度／篩選器、冪等鍵與截止時間。

`KytObservation` 應保留：

- 供應商 request、analysis、screening、alert、case ID；
- 請求、完成與供應商觀測時間、時區及延遲；
- `invalid_input`、`unknown`、`known`、`partial`、`unsupported`、`error` 等明確狀態；
- 原始分數、分數方向與範圍、原始風險級別、規則／模型版本；
- 經明確且版本化映射後才產生的共通顯示級別；
- 實體標籤、風險分類、制裁／觀察名單命中與歸因信心；
- 分開表示的直接與間接曝險，包括百分比／金額、方向與 hop 數；
- 行為指標、觸發規則與門檻；
- 涵蓋不足警告、缺漏與 nullable 欄位；
- 原始回應不可變雜湊、加密儲存位置、adapter 與 taxonomy 版本；
- 所有有損正規化警告。

正規化規則：

1. 永久保留原始回應；正規化資料只是索引，不是取代品。
2. 未確認分數方向與範圍前，不比較數字；不同供應商的 `10` 可能意思相反。
3. 區分未知、未觸發規則、零分與不支援。
4. 區分直接對手方曝險與多跳間接曝險。
5. 風險分類採多對多映射，並保留原始標籤。
6. taxonomy 變更必須經審查與版本化，不得默默改寫歷史結果。
7. 供應商標籤是具有來源與時間的主張，不是永久真相。

### 2.4 供應商整合重點

| 供應商 | 第一階段整合面 | 優先驗證與採購重點 |
|---|---|---|
| **BCS BlockChain Security** | On-Chain Intelligence API；PangoLink 作人工調查升級 | 優先測 TRON/TRC-20、地址標籤、黑白名單與直接／間接曝險；取得 sandbox、API 文件、認證、限流、webhook、版本與部署／資料落地說明 |
| **Chainalysis** | KYT API；必要時連到 Reactor 調查 | 驗證進出金方向、規則門檻、行為告警與調查證據連結；確認現行 API、sandbox、鏈／token 涵蓋、webhook、重新篩查與資料保留 |
| **TRM Labs** | Wallet Screening、Transaction Monitoring、Forensics；MCP 另案評估 | 驗證制裁／分類曝險、hop 路徑與風險變更；確認 schema、授權、間接路徑欄位、webhook／polling、資料區域及 MCP 是否能修改案件狀態 |
| **Elliptic** | 低量同步 AML API；大量 batch 加完成 webhook | 比較同步／非同步一致性、貢獻比例、直接／間接金額與規則證據；確認 rate limit、部分失敗、重新篩查來源、webhook 簽章與 TRON subject 格式 |
| **Crystal Intelligence** | Monitor/Risk Check 或 Expert API；圖譜工具供調查 | 驗證風險分數與對手方拆解、制裁／詐騙曝險及告警到調查的可追溯性；確認 sandbox、TRON/token、規則、告警與報告授權 |
| **AMLBot** | 地址／交易查詢、monitoring subscribe/unsubscribe 與 webhook | 驗證未知與低風險區分、signals、門檻越界與黑名單生命週期；確認正式端點與認證、nonce／重放、簽章、資產涵蓋、版本、限流與 webhook 安全 |
| **Merkle Science** | Wallet/transaction screening、monitoring、Investigations API | 驗證行為與資金來源規則、直接／間接曝險及自訂歸因；確認 Compass/Investigations 授權、專屬環境、認證、case/watchlist、webhook 與資料區域 |
| **Scorechain** | Developer API、transaction monitoring、調查／case hand-off | 驗證分數方向、制裁名單、多跳曝險、情境規則與 TRON/穩定幣；確認 sandbox、文件、鏈／資產、規則版本、EU hosting、webhook 與 case API |
| **Coinfirm / Lukka** | AML Platform、Score/Transaction API、monitoring、risk report、Investigator | 先確認 Coinfirm 被 Lukka 收購後的簽約主體、產品路線、API 所有權與遷移保證；再測地址／交易一致性、TRON、風險指標與告警 |
| **Sardine** | 將加密錢包篩查與持續監控放入更廣泛的詐欺／AML 工作流 | 驗證鏈上風險變更與客戶／裝置訊號的關係；先釐清資料是否來自下游鏈上供應商、資料血緣與比較權限，並限制 workflow 的自動副作用 |

以上是 discovery 基線，不代表已取得合約權利；部分 API 與文件只有完成商務 onboarding 後才能使用。

### 2.5 Adapter 合約與 HTTP 行為

每個 adapter 實作相同的小型狀態機：`capabilities`、本機 `validate`、`submit`、`poll`、可選的
`subscribe`／`unsubscribe`、`verify_webhook`、`normalize` 與 `health`。缺少方法、鏈、token、
方向、深度、webhook 或 monitoring 時，必須回傳 `unsupported`，不得偽造乾淨結果。

所有 HTTP client 必須：

- 設定連線、讀取與總截止時間，限制回應大小；
- 僅針對 `429` 與適當的 `5xx` 做有上限的指數退避與 jitter，遵守 `Retry-After`；
- 支援冪等鍵、供應商別並行／速率／費用預算；
- 從一般日誌遮蔽認證標頭、秘密、客戶參考值及必要時的地址與原始 body；
- 永遠驗證 TLS；proxy 與自訂 CA 必須明確設定；
- 使用 circuit breaker 與 `degraded` 狀態，絕不把服務中斷轉成低風險。

### 2.6 安全、隱私與合規閘門

接入供應商前必須：

- 核准 DPA、允許用途、保留／刪除、次處理者、事故通知、資料位置與跨境傳輸條款；
- 釐清各司法管轄區是否將錢包地址與交易雜湊視為個人資料；
- 分離 sandbox 與 production tenant，使用最小權限且每家供應商不同的秘密；
- 從 CI/OIDC 秘密儲存或企業 vault 在執行期取用憑證，禁止命令列參數傳入；
- 加密原始證據，設定存取日誌、保留期限、刪除與 legal hold；
- 解析 webhook 前先驗簽，驗證時間窗並用 event ID 防重放；
- 凍結、阻擋、終止客戶、修改案件、提交 SAR/STR 或回報標籤前必須人工核准；
- 對 SSRF、惡意／超大回應、CSV 公式注入、webhook 偽造、tenant 混用與敏感日誌外洩做威脅模型。

### 2.7 測試策略

採四層測試：

1. **純核心測試：** schema、分類映射、未知不等於低風險、分數方向、比較邏輯與報告。
2. **錄製合約測試：** 經遮蔽且授權允許保存的回應 fixture、nullable、分頁、部分結果、
   `401/403/404/409/429/5xx` 與 schema drift。
3. **Sandbox 測試：** 合成／新地址、`onchain-qa` 產生的無效 TRON 案例、冪等、限流、polling
   與簽章 webhook 重放。
4. **受控 live 測試：** 經核准的公開地址／交易與既有 13 個 KYT 案例，只能手動或定時執行並
   設費用上限；一般 PR 不得呼叫付費 API。

每家供應商至少驗證：`KYT-06` 新地址保持未知、`KYT-07` 錯誤 checksum 在付費呼叫前被拒絕、
`KYT-08/09` 網路／鏈格式錯誤不會得到誤導分數、`KYT-11` 保留時間與資料／模型變更、
`KYT-12` 地址與交易結果不會無聲矛盾，並完整保存直接／間接曝險、分母、hop、token filter 與方向。

報告只使用三種判定：

- **準則通過／失敗：** 例如錯誤 checksum 必須拒絕等客觀行為；
- **差異：** 供應商不同，但不武斷宣稱唯一真相；
- **不可比較：** 鏈、產品、分數語義、欄位或授權不相容。

### 2.8 交付階段與完成條件

#### Phase 0 — 治理與供應商 discovery

選定一家 pilot、取得書面 sandbox/API 授權，完成矩陣中的採購問題，核准資料分類、DPA、保留
與測試錢包政策。完成條件：非正式環境憑證與條款齊全，不依賴猜測或抓取私人端點。

#### Phase 1 — 供應商中立合約

新增三個 schema、taxonomy、fixture 與遮蔽政策，並在核心加入確定性評估／報告。完成條件：
Rust/npm/Go golden vector 逐位元一致；未知永遠不能映射成低風險；每份報告含 schema/taxonomy 版本。

#### Phase 2 — 第一個 live adapter

實作 `onchain-qa-live` 與一家 adapter。BCS 適合台灣／TRON pilot；Elliptic 的公開 API 文件較完整；
最終依實際 sandbox 授權選擇。完成條件：合約、sandbox、受控 live 測試通過；錯誤／中斷與乾淨
結果可區分；日誌與 artifact 不含秘密或未遮蔽敏感 payload。

#### Phase 3 — Adapter kit 與第二家供應商

抽出共用 HTTP、認證、polling、分頁、webhook 與 taxonomy 元件，加入語義明顯不同的第二家，
產生差異報告與 reviewer 註記。完成條件：第二家不需破壞 schema；差異被表達而非丟棄。

#### Phase 4 — 持續監控與操作工作流

實作訂閱、rescreen、簽章 webhook、防重放、告警生命週期，測試延遲、亂序、重複與供應商中斷。
完成條件：可可靠清理訂閱、事件具冪等性、每個告警可追溯至 query、原始證據、taxonomy 與模型時間。

#### Phase 5 — 擴充與正式環境強化

依司法管轄、TRON 涵蓋、成本、延遲、可解釋性與合約存取排序，而不是只看品牌。加入成功率、
延遲、限流、schema drift、未知率、分類漂移與費用監控，執行災難復原、金鑰輪替、供應商中斷與
資料刪除演練。完成條件：雙供應商 failover 不會把失敗轉成低風險；可從不可變證據重現決策；
合規與資安負責人核准。

### 2.9 完成定義

只有在以下全部成立時，整合計畫才算完成：

- 至少兩家已簽約供應商完整通過共通測試；
- 每一家列名供應商都有 discovery 紀錄或明確的「不整合」決策；
- live client 保持在 WASM／確定性核心之外；
- 無效輸入在付費 API 呼叫前於本機拒絕；
- 原始與正規化證據互相連結、不可變、版本化且受存取控制；
- 未知／不支援／錯誤永遠不能顯示成低風險；
- webhook 已驗簽且防重放；
- live 測試具費用、限流、資料使用與環境防護；
- CI 只跑確定性與合約測試，付費 live 測試另行授權；
- 資安、合規、法務／採購與工程負責人均核准正式使用。

---

## 3. Primary source register / 主要資料來源

- [BCS On-Chain Intelligence API](https://blockchainsecurity.asia/en/services/intelligence-api) — API-first risk scoring, labels, blacklist/whitelist, monitoring, and direct/indirect fund-flow analysis.
- [BCS PangoLink](https://blockchainsecurity.asia/en/products/pangolink) — multi-chain tracing, visual analytics, case management, and investigation workflows.
- [Chainalysis KYT](https://www.chainalysis.com/product/kyt/) — KYT API, continuous monitoring, configurable rules, direct/indirect and behavioral alerts.
- [TRM on-chain compliance](https://www.trmlabs.com/lp/onchain) — Wallet Screening, Transaction Monitoring, Forensics, and related compliance workflows.
- [TRM Wallet Screening API update](https://www.trmlabs.com/resources/blog/june-2025-product-highlights-upgrades-for-expanded-indirect-exposure-and-more) — API risk, attribution, and indirect-exposure details.
- [Elliptic AML API introduction](https://developers.elliptic.co/docs/aml-api-introduction) — synchronous versus batch integration and analysis workflows.
- [Elliptic webhook events](https://developers.elliptic.co/docs/event-payloads) — wallet and transaction screening completion events.
- [Crystal transaction monitoring](https://crystalintelligence.com/crypto-transaction-monitoring-for-banks/) — Monitor API, wallet screening, scores, and counterparty breakdown.
- [AMLBot API documentation](https://docs.amlbot.com/) and [monitoring lifecycle](https://docs.amlbot.com/webApi/monitoring) — address monitoring, thresholds, subscribe, and webhook behavior.
- [Merkle Science wallet and transaction screening](https://studio.merklescience.com/products/wallet-transaction-screening/) and [Investigations API](https://docs.tracker.merklescience.com/reference/getting-started-with-your-api) — screening and enriched investigation data.
- [Scorechain wallet screening](https://www.scorechain.com/resources/crypto-glossary/crypto-address-screening) and [transaction monitoring](https://www.scorechain.com/products/transaction-monitoring) — API-first address screening and ongoing scenario monitoring.
- [Coinfirm/Lukka acquisition](https://lukka.tech/lukka-acquires-coinfirm-bringing-audited-data-to-blockchain-analytics-compliance-and-investigations/) and [Coinfirm service status](https://status.coinfirm.com/) — current ownership plus exposed AML/Score/Transaction API and product surfaces.
- [Sardine AML transaction monitoring](https://www.sardine.ai/transaction-monitoring), [wallet screening](https://www.sardine.ai/learn/wallet-screening), and [crypto monitoring update](https://www.sardine.ai/blog/product-updates-july-2026) — broader fraud/AML context and crypto risk-change monitoring.

