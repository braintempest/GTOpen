import assert from 'node:assert/strict';
import { createSquidControls, parseTokens, squidConfig, usesSquid } from '../web/js/preflop_squid.js';

// Off builds the config it always did.
assert.deepEqual(squidConfig({ on: false, penalty: 2, maxTokens: 1, tokens: '' }, 6), {});
assert.equal(usesSquid({}), false);

// On: the rules and the tokens, empty tokens meaning nobody has one yet.
assert.deepEqual(squidConfig({ on: true, penalty: '2', maxTokens: '1', tokens: '' }, 4),
  { squid: { rules: { penalty: 2, max_tokens: 1, tokens: [0, 0, 0, 0] } } });
assert.deepEqual(squidConfig({ on: true, penalty: 4, maxTokens: 3, tokens: '0, 2 1;0' }, 4).squid.rules.tokens,
  [0, 2, 1, 0]);
assert.equal(usesSquid(squidConfig({ on: true, penalty: 2, maxTokens: 1, tokens: '' }, 3)), true);

// Mistakes are refused with a sentence.
assert.throws(() => parseTokens('0,1', 4), /one number per seat \(4\)/);
assert.throws(() => parseTokens('0,x,0', 3), /whole numbers/);
assert.throws(() => squidConfig({ on: true, penalty: 2, maxTokens: 1, tokens: '0,2,0' }, 3), /more than 1/);
assert.throws(() => squidConfig({ on: true, penalty: 2, maxTokens: 1, tokens: '1,1,0' }, 3), /round is over/);
assert.throws(() => squidConfig({ on: true, penalty: -1, maxTokens: 1, tokens: '' }, 3), /penalty/);

// The controls read the form and fill it from a loaded game.
const label = () => ({ classList: { on: false, toggle(_, v) { this.on = v; } } });
const input = value => { const l = label(); return { value, closest: () => l, l }; };
const els = {
  squid: { checked: false, addEventListener() {} },
  squidPenalty: input('2'), squidMax: input('1'), squidTokens: input(''),
};
const c = createSquidControls(els);
assert.deepEqual(c.config(3), {});
assert.equal(els.squidPenalty.l.classList.on, true, 'greyed while off');
c.load({ squid: { rules: { penalty: 4, max_tokens: 2, tokens: [0, 1, 0] } } });
assert.equal(els.squid.checked, true);
assert.equal(els.squidTokens.value, '0,1,0');
assert.equal(els.squidPenalty.l.classList.on, false);
assert.deepEqual(c.config(3).squid.rules, { penalty: 4, max_tokens: 2, tokens: [0, 1, 0] });
c.load({});
assert.equal(els.squid.checked, false);

console.log('preflop squid ok');
