package hassha

// pump.fun's bonding curve in whole numbers: SOL in lamports (1 SOL = 1,000,000,000) and tokens in raw units (6
// decimals, 1 token = 1,000,000). Every function rounds the way pump.fun's program and its SDK round, so a quote here is
// the quote the Hassha site shows for the same curve and fees. Products pass 2^64, hence math/big. Quo truncates toward
// zero, which is JavaScript's BigInt division and, on the values a curve holds, the floor the program takes.

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"strconv"
	"strings"

	"github.com/Hasshaxp/Hassha-app/sdk/go/internal/js"
)

// The raw units in one SOL and in one token.
const (
	LamportsPerSol = 1_000_000_000
	TokenUnit      = 1_000_000
)

// Curve is a curve's reserves. RealTokens is what is still for sale; when it reaches 0 the coin graduates into a pool.
// The functions here never change a Curve's values; they return new ones.
type Curve struct {
	VirtualSol    *big.Int
	VirtualTokens *big.Int
	RealTokens    *big.Int
	Supply        *big.Int
}

// Fees are in basis points (1 bp = 0.01%). pump.fun takes ProtocolBps and pays the coin's creator CreatorBps.
type Fees struct {
	ProtocolBps *big.Int
	CreatorBps  *big.Int
}

// Launch is a brand new pump.fun coin, as pump.fun's global account sets it (read live with Client.Terms and
// FromTerms). Each call builds fresh values, so changing one curve never changes another.
func Launch() Curve {
	return Curve{
		VirtualSol:    big.NewInt(30_000_000_000),
		VirtualTokens: big.NewInt(1_073_000_000_000_000),
		RealTokens:    big.NewInt(793_100_000_000_000),
		Supply:        big.NewInt(1_000_000_000_000_000),
	}
}

// LaunchFees are the fees a launch pays today: 0.95% to pump.fun and 0.30% to the creator (read live from the terms).
func LaunchFees() Fees {
	return Fees{ProtocolBps: big.NewInt(95), CreatorBps: big.NewInt(30)}
}

func bpsDenom() *big.Int { return big.NewInt(10_000) }

func num(v int64) *big.Int { return big.NewInt(v) }

func clone(v *big.Int) *big.Int { return new(big.Int).Set(v) }

// minOf returns a copy of the smaller value, so callers never hold a pointer into a Curve.
func minOf(a, b *big.Int) *big.Int {
	if a.Cmp(b) < 0 {
		return clone(a)
	}
	return clone(b)
}

// Fee is a fee on amount, rounded up the way the program rounds it.
func Fee(amount, bps *big.Int) *big.Int {
	v := new(big.Int).Mul(amount, bps)
	v.Add(v, bpsDenom())
	v.Sub(v, num(1))
	return v.Quo(v, bpsDenom())
}

// FromTerms turns the terms the site answers (Client.Terms), whose figures are in SOL and whole tokens, into the curve
// and fees. Digits past a unit's places are cut, not rounded, as the TypeScript SDK cuts them.
func FromTerms(t *Terms) (Curve, Fees, error) {
	if t == nil || t.ProtocolFeeBps == nil || t.CreatorFeeBps == nil {
		return Curve{}, Fees{}, errors.New("The terms carry no fees, so no quote can be made.")
	}
	var c Curve
	var err error
	if c.VirtualSol, err = wholeUnits(t.VirtualSol, LamportsPerSol); err != nil {
		return Curve{}, Fees{}, err
	}
	if c.VirtualTokens, err = wholeUnits(t.VirtualTokens, TokenUnit); err != nil {
		return Curve{}, Fees{}, err
	}
	if c.RealTokens, err = wholeUnits(t.CurveTokens, TokenUnit); err != nil {
		return Curve{}, Fees{}, err
	}
	if c.Supply, err = wholeUnits(t.Supply, TokenUnit); err != nil {
		return Curve{}, Fees{}, err
	}
	var f Fees
	if f.ProtocolBps, err = integer(*t.ProtocolFeeBps); err != nil {
		return Curve{}, Fees{}, err
	}
	if f.CreatorBps, err = integer(*t.CreatorFeeBps); err != nil {
		return Curve{}, Fees{}, err
	}
	return c, f, nil
}

// wholeUnits reads v's decimal digits as JavaScript writes them (String(v)) and keeps the unit's places.
func wholeUnits(v float64, unit int64) (*big.Int, error) {
	places := 6
	if unit == LamportsPerSol {
		places = 9
	}
	s := strconv.FormatFloat(v, 'f', -1, 64)
	i, f, _ := strings.Cut(s, ".")
	whole, ok := new(big.Int).SetString(i, 10)
	if !ok { // NaN and infinities
		return nil, fmt.Errorf("Cannot convert %s to a BigInt", js.String(v))
	}
	frac, _ := new(big.Int).SetString((f + strings.Repeat("0", places))[:places], 10)
	whole.Mul(whole, num(unit))
	return whole.Add(whole, frac), nil
}

// integer is JavaScript's BigInt(n): only whole numbers convert.
func integer(v float64) (*big.Int, error) {
	if math.IsInf(v, 0) || math.IsNaN(v) || v != math.Trunc(v) {
		return nil, fmt.Errorf("The number %s cannot be converted to a BigInt because it is not an integer", js.String(v))
	}
	n, _ := new(big.Float).SetFloat64(v).Int(nil)
	return n, nil
}

// BuyTokens is the tokens that lamports buy, fees included in the spend, capped at what is left on the curve. Pass
// Launch() and LaunchFees() for a launch.
func BuyTokens(lamports *big.Int, curve Curve, fees Fees) *big.Int {
	if lamports.Sign() <= 0 || curve.VirtualTokens.Sign() == 0 {
		return num(0)
	}
	input := new(big.Int).Sub(lamports, num(1))
	input.Mul(input, bpsDenom())
	div := new(big.Int).Add(bpsDenom(), fees.ProtocolBps)
	div.Add(div, fees.CreatorBps)
	input.Quo(input, div)
	out := new(big.Int).Mul(input, curve.VirtualTokens)
	out.Quo(out, new(big.Int).Add(curve.VirtualSol, input))
	return minOf(out, curve.RealTokens)
}

// BuyCost is the lamports it costs to buy exactly tokens, fees included, capped at what is left on the curve.
func BuyCost(tokens *big.Int, curve Curve, fees Fees) *big.Int {
	if tokens.Sign() <= 0 || curve.VirtualTokens.Sign() == 0 {
		return num(0)
	}
	sol := priceOf(minOf(tokens, curve.RealTokens), curve)
	cost := clone(sol)
	cost.Add(cost, Fee(sol, fees.ProtocolBps))
	return cost.Add(cost, Fee(sol, fees.CreatorBps))
}

// SellProceeds is the lamports a sale of tokens pays out, after fees.
func SellProceeds(tokens *big.Int, curve Curve, fees Fees) *big.Int {
	if tokens.Sign() <= 0 || curve.VirtualTokens.Sign() == 0 {
		return num(0)
	}
	sol := new(big.Int).Mul(tokens, curve.VirtualSol)
	sol.Quo(sol, new(big.Int).Add(curve.VirtualTokens, tokens))
	out := clone(sol)
	out.Sub(out, Fee(sol, fees.ProtocolBps))
	return out.Sub(out, Fee(sol, fees.CreatorBps))
}

// AfterBuy is the curve after someone buys exactly tokens (the reserves move by the price, never by the fees).
func AfterBuy(curve Curve, tokens *big.Int) Curve {
	n := minOf(tokens, curve.RealTokens)
	if n.Sign() <= 0 {
		return Curve{VirtualSol: clone(curve.VirtualSol), VirtualTokens: clone(curve.VirtualTokens), RealTokens: clone(curve.RealTokens), Supply: clone(curve.Supply)}
	}
	sol := priceOf(n, curve)
	return Curve{
		VirtualSol:    sol.Add(sol, curve.VirtualSol),
		VirtualTokens: new(big.Int).Sub(curve.VirtualTokens, n),
		RealTokens:    new(big.Int).Sub(curve.RealTokens, n),
		Supply:        clone(curve.Supply),
	}
}

// priceOf is the lamports n tokens move into the curve: n * virtualSol / (virtualTokens - n) + 1.
func priceOf(n *big.Int, curve Curve) *big.Int {
	sol := new(big.Int).Mul(n, curve.VirtualSol)
	sol.Quo(sol, new(big.Int).Sub(curve.VirtualTokens, n))
	return sol.Add(sol, num(1))
}

// MarketCap is the coin's market cap in lamports: the curve's price times the whole supply.
func MarketCap(curve Curve) (*big.Int, error) {
	if curve.VirtualTokens.Sign() == 0 {
		return nil, errors.New("A curve with no virtual tokens has no price.")
	}
	v := new(big.Int).Mul(curve.VirtualSol, curve.Supply)
	return v.Quo(v, curve.VirtualTokens), nil
}

// ProgressBps is how far through the curve a coin is, in basis points (10,000 means graduated), against start, the
// tokens for sale when it launched. A nil start means a launch's 793.1M tokens.
func ProgressBps(curve Curve, start *big.Int) *big.Int {
	if start == nil {
		start = Launch().RealTokens
	}
	if start.Sign() <= 0 {
		return num(0)
	}
	sold := new(big.Int).Sub(start, curve.RealTokens)
	if sold.Sign() <= 0 {
		return num(0)
	}
	sold.Mul(sold, bpsDenom())
	return sold.Quo(sold, start)
}

// Graduated is true once every token on the curve has sold.
func Graduated(curve Curve) bool {
	return curve.RealTokens.Sign() == 0
}

// Units writes raw as whole SOL (unit LamportsPerSol) or whole tokens (unit TokenUnit) with every digit kept, e.g.
// "34199203.154141". unit is a power of ten.
func Units(raw *big.Int, unit int64) string {
	u := num(unit)
	places := len(u.String()) - 1
	a := new(big.Int).Abs(raw)
	q, r := new(big.Int).QuoRem(a, u, new(big.Int))
	f := r.String()
	if len(f) < places {
		f = strings.Repeat("0", places-len(f)) + f
	}
	f = strings.TrimRight(f, "0")
	s := q.String()
	if raw.Sign() < 0 {
		s = "-" + s
	}
	if f != "" {
		s += "." + f
	}
	return s
}
