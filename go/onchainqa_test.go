package onchainqa

import (
	"context"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"testing"
)

// The shared golden vectors live at the repository root. They are not part of the published
// module, so the conformance tests skip when the module is used outside this repository.
const testdata = "../testdata"

type vectors struct {
	Validate []struct {
		Chain    string          `json:"chain"`
		Input    string          `json:"input"`
		Expected json.RawMessage `json:"expected"`
	} `json:"validate"`
	Detect []struct {
		Input    string          `json:"input"`
		Expected json.RawMessage `json:"expected"`
	} `json:"detect"`
	Generate []struct {
		Seed     uint64          `json:"seed"`
		Expected json.RawMessage `json:"expected"`
	} `json:"generate"`
	Ledger []struct {
		File     string `json:"file"`
		Expected struct {
			OK json.RawMessage `json:"ok"`
		} `json:"expected"`
	} `json:"ledger"`
	CLI []struct {
		Args   []string `json:"args"`
		Stdout string   `json:"stdout"`
		Stderr string   `json:"stderr"`
		Exit   int      `json:"exit"`
	} `json:"cli"`
}

func load(t *testing.T) (*QA, vectors) {
	t.Helper()
	raw, err := os.ReadFile(filepath.Join(testdata, "vectors.json"))
	if errors.Is(err, os.ErrNotExist) {
		t.Skip("testdata/vectors.json not available outside the repository")
	}
	if err != nil {
		t.Fatal(err)
	}
	var v vectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	ctx := context.Background()
	q, err := New(ctx)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = q.Close(ctx) })
	return q, v
}

// sameJSON compares by value, independent of key order.
func sameJSON(t *testing.T, name string, got any, want json.RawMessage) {
	t.Helper()
	var a, b any
	g, _ := json.Marshal(got)
	if err := json.Unmarshal(g, &a); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(want, &b); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(a, b) {
		t.Errorf("%s:\n got  %s\n want %s", name, g, want)
	}
}

func TestVectors(t *testing.T) {
	q, v := load(t)
	ctx := context.Background()

	for _, c := range v.Validate {
		got, err := q.ValidateAddressOn(ctx, c.Chain, c.Input)
		if err != nil {
			t.Fatal(err)
		}
		sameJSON(t, "validate "+c.Chain+" "+c.Input, got, c.Expected)
	}
	for _, c := range v.Detect {
		got, err := q.DetectChain(ctx, c.Input)
		if err != nil {
			t.Fatal(err)
		}
		sameJSON(t, "detect "+c.Input, got, c.Expected)
	}
	for _, c := range v.Generate {
		got, err := q.GenerateInputs(ctx, c.Seed)
		if err != nil {
			t.Fatal(err)
		}
		sameJSON(t, "generate", got, c.Expected)
	}
	for _, c := range v.Ledger {
		csv, err := os.ReadFile(filepath.Join(testdata, c.File))
		if err != nil {
			t.Fatal(err)
		}
		got, err := q.CheckLedgerCSV(ctx, string(csv))
		if err != nil {
			t.Fatal(err)
		}
		sameJSON(t, "ledger "+c.File, got, c.Expected.OK)
	}
	read := func(p string) (string, error) {
		b, err := os.ReadFile(filepath.Join(testdata, p))
		return string(b), err
	}
	for _, c := range v.CLI {
		got, err := q.RunCLI(ctx, c.Args, read)
		if err != nil {
			t.Fatal(err)
		}
		if got.Stdout != c.Stdout || got.Stderr != c.Stderr || got.Exit != c.Exit {
			t.Errorf("cli %v: got exit %d stdout %q stderr %q", c.Args, got.Exit, got.Stdout, got.Stderr)
		}
	}
}

func TestRandomInputsDiffer(t *testing.T) {
	ctx := context.Background()
	q, err := New(ctx)
	if err != nil {
		t.Fatal(err)
	}
	defer q.Close(ctx) //nolint:errcheck
	a, err := q.GenerateRandomInputs(ctx)
	if err != nil {
		t.Fatal(err)
	}
	b, _ := q.GenerateRandomInputs(ctx)
	if a[0].Input == b[0].Input {
		t.Fatal("two random generations produced the same address")
	}
}

func TestValidateAddressDefaultsToTron(t *testing.T) {
	ctx := context.Background()
	q, err := New(ctx)
	if err != nil {
		t.Fatal(err)
	}
	defer q.Close(ctx) //nolint:errcheck
	v, err := q.ValidateAddress(ctx, "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t")
	if err != nil || !v.Valid {
		t.Fatalf("got %+v, %v", v, err)
	}
	_, err = q.ValidateAddressOn(ctx, "doge", "x")
	var e *Error
	if !errors.As(err, &e) || e.Code != "invalid_input" {
		t.Fatalf("got %v, want invalid_input", err)
	}
}

func TestErrorsCarryACode(t *testing.T) {
	ctx := context.Background()
	q, err := New(ctx)
	if err != nil {
		t.Fatal(err)
	}
	defer q.Close(ctx) //nolint:errcheck
	_, err = q.CheckLedgerCSV(ctx, "a\n")
	var e *Error
	if !errors.As(err, &e) || e.Code != "no_rows" {
		t.Fatalf("got %v, want no_rows", err)
	}
}

func TestConcurrentUse(t *testing.T) {
	ctx := context.Background()
	q, err := New(ctx)
	if err != nil {
		t.Fatal(err)
	}
	defer q.Close(ctx) //nolint:errcheck
	done := make(chan error, 16)
	for i := 0; i < 16; i++ {
		go func() {
			v, err := q.ValidateAddress(ctx, "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6t")
			if err == nil && !v.Valid {
				err = errors.New("valid address reported invalid")
			}
			done <- err
		}()
	}
	for i := 0; i < 16; i++ {
		if err := <-done; err != nil {
			t.Fatal(err)
		}
	}
}
