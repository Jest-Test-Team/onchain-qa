// Command onchain-qa is the Go build of the onchain-qa CLI. Output is identical to the Rust and
// npm builds because parsing and formatting run in the shared core.
package main

import (
	"context"
	"fmt"
	"os"

	onchainqa "github.com/Jest-Test-Team/onchain-qa/go"
)

func main() {
	ctx := context.Background()
	q, err := onchainqa.New(ctx)
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(2)
	}
	defer q.Close(ctx) //nolint:errcheck
	res, err := q.RunCLI(ctx, os.Args[1:], func(p string) (string, error) {
		b, err := os.ReadFile(p)
		return string(b), err
	})
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(2)
	}
	fmt.Fprint(os.Stdout, res.Stdout)
	fmt.Fprint(os.Stderr, res.Stderr)
	os.Exit(res.Exit)
}
