"""What a creator's first buy gets at launch, at five sizes, from pump.fun's curve math and from the site.

    python3 examples/dev_buy.py          (HASSHA_URL=<another site> to point it elsewhere)

The local math and the site's quote must agree to the last digit; a line says so for each size.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "sdk", "python"))

from hassha import Hassha, TOKEN_UNIT, buy_tokens, from_terms, units  # noqa: E402


def main() -> int:
    hassha = Hassha()
    curve, fees = from_terms(hassha.terms())
    for sol in (0.1, 0.5, 1, 5, 20):
        mine = units(buy_tokens(round(sol * 1_000_000_000), curve, fees), TOKEN_UNIT)
        site = hassha.quote(sol)
        same = mine == repr(site["tokens"]) or float(mine) == site["tokens"]
        print(f"{sol:>5} SOL  {float(mine):>16,.6f} tokens  {site['pct']:6.2f}% of the supply  {'same as the site' if same else 'site: ' + str(site['tokens'])}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
