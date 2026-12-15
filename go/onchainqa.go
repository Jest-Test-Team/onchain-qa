// Package onchainqa is a QA toolkit for blockchain tracing and KYT tools: address validation and
// chain detection for TRON, EVM chains, Bitcoin and Solana, edge-case TRON inputs, ledger
// running-balance checks, and a KYT test oracle.
//
// The logic is the Rust core compiled to WebAssembly and run with wazero (pure Go, no cgo), so
// results are identical to the Rust crate and the npm package.
package onchainqa

import (
	"context"
	"crypto/rand"
	_ "embed"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"strings"
	"sync"

	"github.com/tetratelabs/wazero"
	"github.com/tetratelabs/wazero/api"
)

//go:embed onchain_qa.wasm
var wasmModule []byte

// ABIMajor is the ABI major revision this package understands.
const ABIMajor = "1"

// Error is an operation error returned by the core.
type Error struct {
	Code    string `json:"code"`
	Message string `json:"message"`
}

func (e *Error) Error() string { return e.Code + ": " + e.Message }

// Chains accepted by ValidateAddressOn.
const (
	ChainTron = "tron"
	ChainEVM  = "evm"
	ChainBTC  = "btc"
	ChainSol  = "sol"
)

// Validation is the result of validating one address.
type Validation struct {
	Input   string `json:"input"`
	Valid   bool   `json:"valid"`
	Reason  string `json:"reason,omitempty"`
	Message string `json:"message,omitempty"`
	// Note is something to know about a valid address, such as "it has no checksum".
	Note string `json:"note,omitempty"`
}

// ChainMatch is a chain on which an address is valid.
type ChainMatch struct {
	Chain string `json:"chain"`
	Note  string `json:"note,omitempty"`
}

// Likely is, for an address valid on no chain, the chain it looks like and why it fails there.
type Likely struct {
	Chain   string `json:"chain"`
	Reason  string `json:"reason"`
	Message string `json:"message"`
}

// Detection says which chains an address is valid on.
type Detection struct {
	Input   string       `json:"input"`
	Matches []ChainMatch `json:"matches"`
	Likely  *Likely      `json:"likely,omitempty"`
}

// GenCase is one generated edge-case input and the behaviour a correct tool should show.
type GenCase struct {
	ID               string `json:"id"`
	Kind             string `json:"kind"`
	Input            string `json:"input"`
	ValidTronAddress bool   `json:"valid_tron_address"`
	Expected         string `json:"expected"`
}

// Mismatch is a row whose balance does not follow from the previous row.
type Mismatch struct {
	Line     int    `json:"line"`
	Time     string `json:"time"`
	Expected string `json:"expected"`
	Actual   string `json:"actual"`
}

// LedgerReport is the result of checking a ledger's running balance.
type LedgerReport struct {
	Rows                   int        `json:"rows"`
	Transactions           int        `json:"transactions"`
	SharedHashTransactions int        `json:"shared_hash_transactions"`
	SharedTimestamps       int        `json:"shared_timestamps"`
	NaiveMismatches        []Mismatch `json:"naive_mismatches"`
	Consistent             bool       `json:"consistent"`
	Opening                string     `json:"opening"`
	Placed                 int        `json:"placed"`
	Reached                string     `json:"reached"`
}

// KytCase is one case of the KYT test oracle.
type KytCase struct {
	ID          string `json:"id"`
	Area        string `json:"area"`
	Input       string `json:"input"`
	HowToObtain string `json:"how_to_obtain"`
	Expected    string `json:"expected"`
	Why         string `json:"why"`
}

// CLIResult is the output of a CLI run.
type CLIResult struct {
	Stdout    string   `json:"stdout"`
	Stderr    string   `json:"stderr"`
	Exit      int      `json:"exit"`
	NeedFiles []string `json:"need_files,omitempty"`
}

// QA is a loaded module. It is safe for concurrent use; calls are serialized because a module
// instance has a single linear memory.
type QA struct {
	mu      sync.Mutex
	rt      wazero.Runtime
	mod     api.Module
	alloc   api.Function
	free    api.Function
	call    api.Function
	Version string
}

// New compiles and instantiates the embedded module.
func New(ctx context.Context) (*QA, error) {
	rt := wazero.NewRuntime(ctx)
	mod, err := rt.Instantiate(ctx, wasmModule)
	if err != nil {
		_ = rt.Close(ctx)
		return nil, fmt.Errorf("onchainqa: instantiate: %w", err)
	}
	q := &QA{rt: rt, mod: mod, alloc: mod.ExportedFunction("oqa_alloc"), free: mod.ExportedFunction("oqa_free"), call: mod.ExportedFunction("oqa_call")}
	if q.alloc == nil || q.free == nil || q.call == nil {
		_ = rt.Close(ctx)
		return nil, fmt.Errorf("onchainqa: module does not export the oqa ABI")
	}
	var v struct {
		ABI    string `json:"abi"`
		Module string `json:"module"`
	}
	if err := q.Call(ctx, "abi.version", nil, &v); err != nil {
		_ = rt.Close(ctx)
		return nil, err
	}
	if !strings.HasPrefix(v.ABI, ABIMajor+".") {
		_ = rt.Close(ctx)
		return nil, fmt.Errorf("onchainqa: unsupported ABI %q", v.ABI)
	}
	q.Version = v.Module
	return q, nil
}

// Close releases the runtime.
func (q *QA) Close(ctx context.Context) error { return q.rt.Close(ctx) }

func (q *QA) write(ctx context.Context, b []byte) (uint32, error) {
	res, err := q.alloc.Call(ctx, uint64(len(b)))
	if err != nil {
		return 0, err
	}
	ptr := uint32(res[0])
	if len(b) > 0 && !q.mod.Memory().Write(ptr, b) {
		return 0, fmt.Errorf("onchainqa: write out of range")
	}
	return ptr, nil
}

// CallRaw invokes op with raw JSON input and returns the raw response envelope.
func (q *QA) CallRaw(ctx context.Context, op string, input []byte) ([]byte, error) {
	q.mu.Lock()
	defer q.mu.Unlock()
	opPtr, err := q.write(ctx, []byte(op))
	if err != nil {
		return nil, err
	}
	defer q.free.Call(ctx, uint64(opPtr), uint64(len(op))) //nolint:errcheck
	inPtr, err := q.write(ctx, input)
	if err != nil {
		return nil, err
	}
	defer q.free.Call(ctx, uint64(inPtr), uint64(len(input))) //nolint:errcheck
	res, err := q.call.Call(ctx, uint64(opPtr), uint64(len(op)), uint64(inPtr), uint64(len(input)))
	if err != nil {
		return nil, fmt.Errorf("onchainqa: call %s: %w", op, err)
	}
	ptr, n := uint32(res[0]>>32), uint32(res[0])
	buf, ok := q.mod.Memory().Read(ptr, n)
	if !ok {
		return nil, fmt.Errorf("onchainqa: read out of range")
	}
	out := append([]byte(nil), buf...)
	_, _ = q.free.Call(ctx, uint64(ptr), uint64(n))
	return out, nil
}

// Call invokes op with in marshaled as JSON and unmarshals the result into out (may be nil).
func (q *QA) Call(ctx context.Context, op string, in, out any) error {
	input, err := json.Marshal(in)
	if err != nil {
		return err
	}
	raw, err := q.CallRaw(ctx, op, input)
	if err != nil {
		return err
	}
	var env struct {
		OK  json.RawMessage `json:"ok"`
		Err *Error          `json:"err"`
	}
	if err := json.Unmarshal(raw, &env); err != nil {
		return fmt.Errorf("onchainqa: bad envelope: %w", err)
	}
	if env.Err != nil {
		return env.Err
	}
	if out == nil {
		return nil
	}
	return json.Unmarshal(env.OK, out)
}

// Entropy returns 40 hex characters of fresh randomness.
func Entropy() (string, error) {
	b := make([]byte, 20)
	if _, err := rand.Read(b); err != nil {
		return "", err
	}
	return hex.EncodeToString(b), nil
}

// ValidateAddress validates a TRON address and says why it is invalid.
func (q *QA) ValidateAddress(ctx context.Context, address string) (Validation, error) {
	return q.ValidateAddressOn(ctx, ChainTron, address)
}

// ValidateAddressOn validates an address on a chain (ChainTron, ChainEVM, ChainBTC or ChainSol)
// and says why it is invalid.
func (q *QA) ValidateAddressOn(ctx context.Context, chain, address string) (Validation, error) {
	var v Validation
	err := q.Call(ctx, "address.validate", map[string]string{"address": address, "chain": chain}, &v)
	return v, err
}

// DetectChain says which chains an address is valid on, or which chain it looks like and why it
// fails there.
func (q *QA) DetectChain(ctx context.Context, address string) (Detection, error) {
	var d Detection
	err := q.Call(ctx, "address.detect", map[string]string{"address": address}, &d)
	return d, err
}

// GenerateInputs returns edge-case inputs for a seed. Use GenerateRandomInputs for fresh ones.
func (q *QA) GenerateInputs(ctx context.Context, seed uint64) ([]GenCase, error) {
	var out []GenCase
	err := q.Call(ctx, "address.generate", map[string]uint64{"seed": seed}, &out)
	return out, err
}

// GenerateRandomInputs returns edge-case inputs built from fresh randomness.
func (q *QA) GenerateRandomInputs(ctx context.Context) ([]GenCase, error) {
	e, err := Entropy()
	if err != nil {
		return nil, err
	}
	var out []GenCase
	err = q.Call(ctx, "address.generate", map[string]string{"entropy": e}, &out)
	return out, err
}

// CheckLedgerCSV reconstructs an exported ledger's running balance from CSV text.
func (q *QA) CheckLedgerCSV(ctx context.Context, csv string) (LedgerReport, error) {
	var r LedgerReport
	err := q.Call(ctx, "ledger.check_csv", map[string]string{"csv": csv}, &r)
	return r, err
}

// KytCases returns the KYT test oracle.
func (q *QA) KytCases(ctx context.Context) ([]KytCase, error) {
	var out []KytCase
	err := q.Call(ctx, "cases.kyt", nil, &out)
	return out, err
}

// RunCLI runs the command line. readFile returns a file's text when a command needs one.
func (q *QA) RunCLI(ctx context.Context, args []string, readFile func(string) (string, error)) (CLIResult, error) {
	e, err := Entropy()
	if err != nil {
		return CLIResult{}, err
	}
	files := map[string]string{}
	for {
		var res CLIResult
		req := map[string]any{"args": args, "files": files, "entropy": e}
		if err := q.Call(ctx, "cli.run", req, &res); err != nil {
			return CLIResult{}, err
		}
		if len(res.NeedFiles) == 0 {
			return res, nil
		}
		for _, p := range res.NeedFiles {
			text, err := readFile(p)
			if err != nil {
				return CLIResult{}, fmt.Errorf("cannot read %s: %w", p, err)
			}
			files[p] = text
		}
	}
}
