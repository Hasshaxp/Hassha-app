// Package raw lets the CLI see the JSON a call answered, so --json prints the answer as the site wrote it (fields the
// typed structs do not hold included), as the TypeScript CLI does. It is internal: the public API stays typed.
package raw

import "context"

type key struct{}

// With returns a context whose call stores the JSON it answered in dst.
func With(ctx context.Context, dst *[]byte) context.Context {
	return context.WithValue(ctx, key{}, dst)
}

// Keep stores data for a context made by With; for any other context it does nothing.
func Keep(ctx context.Context, data []byte) {
	if dst, ok := ctx.Value(key{}).(*[]byte); ok {
		*dst = data
	}
}
