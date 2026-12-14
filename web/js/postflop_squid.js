// Squid Game payouts for postflop spots: a Preflop Lab flop from a squid game
// carries `squid[w][p]` (bb player p gains when player w wins the pot), and
// the postflop solve adds them on top of chips. This shows that it is on, who
// gains what, and lets it be turned off; spot requests carry it.

const fmt = x => (x > 0 ? '+' : x < 0 ? '−' : '') + Math.abs(+x).toFixed(2).replace(/\.?0+$/, '');

/** The bonus matrix as one canonical string, or null. */
export function squidFingerprint(squid) {
  if (!squid) return null;
  return JSON.stringify(squid.map(row => row.map(x => Math.round(+x * 1e4) / 1e4)));
}

/**
 * Builds the line after `anchor`. `names()` gives the players' names in the
 * spot's order (OOP first, or action order for three players).
 */
export function createPostflopSquid(anchor, { names = () => [], onChange = () => {} } = {}) {
  const box = document.createElement('div');
  box.className = 'postflop-squid hidden';
  const text = document.createElement('span');
  const off = document.createElement('button');
  off.type = 'button';
  off.className = 'btn-small';
  off.textContent = 'turn off';
  off.addEventListener('click', () => { set(null); onChange(); });
  box.append(text, ' ', off);
  anchor.after(box);
  let squid = null;

  function render() {
    box.classList.toggle('hidden', !squid);
    if (!squid) return;
    const who = names();
    const name = i => who[i] || ['first', 'second', 'third'][i];
    const rows = squid.map((row, w) => `${name(w)} wins: `
      + row.map((x, p) => `${name(p)} ${fmt(x)}`).join(', '));
    text.textContent = `Squid payouts on (bb, on top of the pot) · ${rows.join(' · ')}`;
  }

  function set(value) {
    squid = Array.isArray(value) && value.length ? value.map(r => r.map(Number)) : null;
    render();
  }

  return {
    set,
    get: () => squid,
    /** The request field: the matrix when it fits `players`, else null. */
    request: players => (squid && squid.length === players ? squid : null),
    refresh: render,
  };
}
