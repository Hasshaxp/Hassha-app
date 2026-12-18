package hassha

// The curve against spec/curve-vectors.json (shared by every SDK), and the launch quotes the Hassha site answered on
// 2026-12-18.

import (
	"encoding/json"
	"math"
	"math/big"
	"os"
	"testing"
)

type specCurve struct {
	VirtualSol    string `json:"virtualSol"`
	VirtualTokens string `json:"virtualTokens"`
	RealTokens    string `json:"realTokens"`
	Supply        string `json:"supply"`
}

type specTrade struct {
	State       string `json:"state"`
	Fees        string `json:"fees"`
	ProtocolBps string `json:"protocolBps"`
	CreatorBps  string `json:"creatorBps"`
	Lamports    string `json:"lamports"`
	Tokens      string `json:"tokens"`
}

type spec struct {
	Launch specCurve `json:"launch"`
	Fee    []struct {
		Amount string `json:"amount"`
		Bps    string `json:"bps"`
		Fee    string `json:"fee"`
	} `json:"fee"`
	States []struct {
		Name        string    `json:"name"`
		Curve       specCurve `json:"curve"`
		MarketCap   *string   `json:"marketCap"`
		ProgressBps string    `json:"progressBps"`
	} `json:"states"`
	AfterBuy []struct {
		Tokens string    `json:"tokens"`
		Curve  specCurve `json:"curve"`
	} `json:"afterBuy"`
	BuyTokens    []specTrade `json:"buyTokens"`
	BuyCost      []specTrade `json:"buyCost"`
	SellProceeds []specTrade `json:"sellProceeds"`
}

func loadSpec(t *testing.T) spec {
	t.Helper()
	b, err := os.ReadFile("../../spec/curve-vectors.json")
	if err != nil {
		t.Fatalf("read the shared curve vectors: %v", err)
	}
	var v spec
	if err := json.Unmarshal(b, &v); err != nil {
		t.Fatalf("parse the shared curve vectors: %v", err)
	}
	return v
}

func bigOf(t *testing.T, s string) *big.Int {
	t.Helper()
	v, ok := new(big.Int).SetString(s, 10)
	if !ok {
		t.Fatalf("%q is not an integer", s)
	}
	return v
}

func (c specCurve) curve(t *testing.T) Curve {
	return Curve{bigOf(t, c.VirtualSol), bigOf(t, c.VirtualTokens), bigOf(t, c.RealTokens), bigOf(t, c.Supply)}
}

func (v specTrade) fees(t *testing.T) Fees {
	return Fees{ProtocolBps: bigOf(t, v.ProtocolBps), CreatorBps: bigOf(t, v.CreatorBps)}
}

func sameCurve(t *testing.T, name string, got, want Curve) {
	t.Helper()
	if got.VirtualSol.Cmp(want.VirtualSol) != 0 || got.VirtualTokens.Cmp(want.VirtualTokens) != 0 ||
		got.RealTokens.Cmp(want.RealTokens) != 0 || got.Supply.Cmp(want.Supply) != 0 {
		t.Errorf("%s: got {%v %v %v %v}, want {%v %v %v %v}", name, got.VirtualSol, got.VirtualTokens, got.RealTokens, got.Supply,
			want.VirtualSol, want.VirtualTokens, want.RealTokens, want.Supply)
	}
}

func states(t *testing.T, v spec) map[string]Curve {
	m := map[string]Curve{}
	for _, s := range v.States {
		m[s.Name] = s.Curve.curve(t)
	}
	return m
}

func TestLaunchIsTheSpecs(t *testing.T) {
	sameCurve(t, "launch", Launch(), loadSpec(t).Launch.curve(t))
	if f := LaunchFees(); f.ProtocolBps.Int64() != 95 || f.CreatorBps.Int64() != 30 {
		t.Errorf("launch fees: got %v and %v bps, want 95 and 30", f.ProtocolBps, f.CreatorBps)
	}
}

func TestLaunchValuesAreFresh(t *testing.T) {
	c, f := Launch(), LaunchFees()
	c.RealTokens.SetInt64(0)
	f.ProtocolBps.SetInt64(0)
	if Launch().RealTokens.Sign() == 0 || LaunchFees().ProtocolBps.Sign() == 0 {
		t.Fatal("changing one launch curve or fee set changed the next one")
	}
}

func TestFeesRoundUp(t *testing.T) {
	v := loadSpec(t)
	for _, f := range v.Fee {
		if got := Fee(bigOf(t, f.Amount), bigOf(t, f.Bps)); got.String() != f.Fee {
			t.Errorf("fee on %s at %s bps: got %v, want %s", f.Amount, f.Bps, got, f.Fee)
		}
	}
}

func TestMarketCapAndProgressForEveryState(t *testing.T) {
	v := loadSpec(t)
	for _, s := range v.States {
		c := s.Curve.curve(t)
		if got := ProgressBps(c, nil); got.String() != s.ProgressBps {
			t.Errorf("%s progress: got %v, want %s", s.Name, got, s.ProgressBps)
		}
		if s.MarketCap != nil {
			got, err := MarketCap(c)
			if err != nil || got.String() != *s.MarketCap {
				t.Errorf("%s market cap: got %v (%v), want %s", s.Name, got, err, *s.MarketCap)
			}
		}
	}
	all := states(t, v)
	if !Graduated(all["graduated"]) || Graduated(all["launch"]) {
		t.Error("graduated: want true for the graduated state and false at launch")
	}
	if _, err := MarketCap(Curve{big.NewInt(1), big.NewInt(0), big.NewInt(0), big.NewInt(1)}); err == nil {
		t.Error("a curve with no virtual tokens should have no market cap")
	}
	if got := ProgressBps(all["after 400M tokens"], big.NewInt(0)); got.Sign() != 0 {
		t.Errorf("progress against no tokens: got %v, want 0", got)
	}
}

func TestTheCurveAfterABuy(t *testing.T) {
	for _, v := range loadSpec(t).AfterBuy {
		sameCurve(t, v.Tokens+" tokens", AfterBuy(Launch(), bigOf(t, v.Tokens)), v.Curve.curve(t))
	}
}

func TestBuysBySol(t *testing.T) {
	v := loadSpec(t)
	all := states(t, v)
	for _, b := range v.BuyTokens {
		if got := BuyTokens(bigOf(t, b.Lamports), all[b.State], b.fees(t)); got.String() != b.Tokens {
			t.Errorf("%s lamports, %s, %s fees: got %v, want %s", b.Lamports, b.State, b.Fees, got, b.Tokens)
		}
	}
}

func TestBuysByTokens(t *testing.T) {
	v := loadSpec(t)
	all := states(t, v)
	for _, b := range v.BuyCost {
		if got := BuyCost(bigOf(t, b.Tokens), all[b.State], b.fees(t)); got.String() != b.Lamports {
			t.Errorf("%s tokens, %s, %s fees: got %v, want %s", b.Tokens, b.State, b.Fees, got, b.Lamports)
		}
	}
}

func TestSales(t *testing.T) {
	v := loadSpec(t)
	all := states(t, v)
	for _, s := range v.SellProceeds {
		if got := SellProceeds(bigOf(t, s.Tokens), all[s.State], s.fees(t)); got.String() != s.Lamports {
			t.Errorf("%s tokens, %s, %s fees: got %v, want %s", s.Tokens, s.State, s.Fees, got, s.Lamports)
		}
	}
}

func TestTheSitesOwnLaunchQuotes(t *testing.T) {
	// what the Hassha site's /api/launch?action=quote answered on 2026-12-18
	site := []struct {
		sol  float64
		want string
	}{{0.1, "3520918.746848"}, {1, "34199203.154141"}, {5, "151660777.334045"}, {50, "667496111.968053"}}
	for _, q := range site {
		lamports, _ := new(big.Float).SetFloat64(math.Round(q.sol * 1e9)).Int(nil)
		if got := Units(BuyTokens(lamports, Launch(), LaunchFees()), TokenUnit); got != q.want {
			t.Errorf("%v SOL: got %s tokens, want %s", q.sol, got, q.want)
		}
	}
}

func TestInputsStayUnchanged(t *testing.T) {
	c, f := Launch(), LaunchFees()
	BuyTokens(big.NewInt(LamportsPerSol), c, f)
	BuyCost(big.NewInt(TokenUnit), c, f)
	SellProceeds(big.NewInt(TokenUnit), c, f)
	AfterBuy(c, big.NewInt(100*TokenUnit))
	AfterBuy(c, big.NewInt(0))
	_, _ = MarketCap(c)
	ProgressBps(c, nil)
	sameCurve(t, "after every call", c, Launch())
	// a buy capped at what is left is a copy, never the curve's own value
	all := BuyTokens(big.NewInt(1000*LamportsPerSol), c, f)
	all.SetInt64(0)
	if c.RealTokens.Sign() == 0 {
		t.Fatal("changing a capped buy changed the curve")
	}
}

func TestTermsFromTheSiteBecomeTheLaunchCurve(t *testing.T) {
	c, f, err := FromTerms(&Terms{VirtualSol: 30, VirtualTokens: 1073000000, CurveTokens: 793100000, Supply: 1000000000, ProtocolFeeBps: ptr(95.0), CreatorFeeBps: ptr(30.0)})
	if err != nil {
		t.Fatal(err)
	}
	sameCurve(t, "terms", c, Launch())
	if f.ProtocolBps.Int64() != 95 || f.CreatorBps.Int64() != 30 {
		t.Errorf("fees: got %v and %v, want 95 and 30", f.ProtocolBps, f.CreatorBps)
	}
	// digits past a unit's places are cut, not rounded
	c, _, _ = FromTerms(&Terms{VirtualSol: 30.0000000019, VirtualTokens: 1.0000019, CurveTokens: 1, Supply: 1, ProtocolFeeBps: ptr(95.0), CreatorFeeBps: ptr(30.0)})
	if c.VirtualSol.String() != "30000000001" || c.VirtualTokens.String() != "1000001" {
		t.Errorf("cut digits: got %v and %v, want 30000000001 and 1000001", c.VirtualSol, c.VirtualTokens)
	}
	if _, _, err := FromTerms(&Terms{VirtualSol: 30, VirtualTokens: 1, CurveTokens: 1, Supply: 1, CreatorFeeBps: ptr(30.0)}); err == nil {
		t.Error("terms without a protocol fee should give no curve")
	}
	if _, _, err := FromTerms(&Terms{VirtualSol: 30, VirtualTokens: 1, CurveTokens: 1, Supply: 1, ProtocolFeeBps: ptr(9.5), CreatorFeeBps: ptr(30.0)}); err == nil {
		t.Error("a fee of 9.5 bps is not a whole number and should fail, as BigInt(9.5) does")
	}
	if _, _, err := FromTerms(nil); err == nil {
		t.Error("no terms should give no curve")
	}
}

func TestUnitsKeepEveryDigit(t *testing.T) {
	cases := []struct {
		raw  int64
		unit int64
		want string
	}{
		{34_199_203_154_141, TokenUnit, "34199203.154141"},
		{1_500_000_000, LamportsPerSol, "1.5"},
		{7, TokenUnit, "0.000007"},
		{-2_000_000, TokenUnit, "-2"},
		{0, TokenUnit, "0"},
		{-5, TokenUnit, "-0.000005"},
		{42, 1, "42"},
	}
	for _, c := range cases {
		if got := Units(big.NewInt(c.raw), c.unit); got != c.want {
			t.Errorf("Units(%d, %d) = %q, want %q", c.raw, c.unit, got, c.want)
		}
	}
}
