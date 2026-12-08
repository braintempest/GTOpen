// The Preflop Lab's Squid Game settings. The winner of a hand takes a squid
// token (up to a maximum each); when all players but one hold a token, the
// player without one pays every other player the penalty per token they
// hold. The engine turns the rules and the tokens each seat holds now into a
// bonus per seat for winning the hand (crates/solver/src/preflop/squid.rs).
//
// Off builds the config it always did (no `squid` key). Tokens are typed in
// seat order, the order the seats are listed on the page (UTG first, BB last).

/** Tokens per seat from the text box: one whole number per seat, or all 0 when empty. */
export function parseTokens(text, n) {
  const parts = String(text ?? '').split(/[\s,;]+/).filter(Boolean);
  if (!parts.length) return Array(n).fill(0);
  const tokens = parts.map(Number);
  if (tokens.some(t => !Number.isInteger(t) || t < 0)) {
    throw new Error('Squid tokens must be whole numbers, one per seat.');
  }
  if (tokens.length !== n) {
    throw new Error(`Squid tokens: give one number per seat (${n}), in seat order.`);
  }
  return tokens;
}

/** Engine fields from the form's values. Nothing at all when Squid is off. */
export function squidConfig({ on, penalty, maxTokens, tokens }, n) {
  if (!on) return {};
  const p = Number(penalty);
  if (!(Number.isFinite(p) && p >= 0)) throw new Error('The squid penalty must be a number of big blinds.');
  const max = Math.round(Number(maxTokens) || 1);
  if (max < 1 || max > 6) throw new Error('Max squid tokens must be 1 to 6.');
  const held = parseTokens(tokens, n);
  if (held.some(t => t > max)) throw new Error(`A seat holds more than ${max} squid tokens.`);
  if (held.filter(t => t === 0).length < 2) {
    throw new Error('The squid round is over: at least two seats must be without a token.');
  }
  return { squid: { rules: { penalty: p, max_tokens: max, tokens: held } } };
}

/** Whether a game has Squid bonuses. */
export const usesSquid = cfg => !!cfg?.squid;

/** The form's controls: `els.squid` (checkbox), `squidPenalty`, `squidMax`, `squidTokens`. */
export function createSquidControls(els) {
  const fields = [els.squidPenalty, els.squidMax, els.squidTokens];
  const sync = () => fields.forEach(f => f?.closest?.('label')?.classList.toggle('pfl-off', !els.squid.checked));
  els.squid.addEventListener?.('change', sync);
  sync();
  return {
    /** Engine fields for `n` seats. Throws with a sentence the page can show. */
    config: n => squidConfig({
      on: els.squid.checked, penalty: els.squidPenalty.value,
      maxTokens: els.squidMax.value, tokens: els.squidTokens.value,
    }, n),
    /** Fill the form from a loaded game. */
    load(cfg) {
      const r = cfg?.squid?.rules;
      els.squid.checked = !!cfg?.squid;
      if (r) {
        els.squidPenalty.value = String(r.penalty);
        els.squidMax.value = String(r.max_tokens ?? 1);
        els.squidTokens.value = (r.tokens || []).join(',');
      }
      sync();
    },
    fields: [els.squid, ...fields],
  };
}
