import { Kit, setDetail } from './kit.js'; import { spec } from './spec.js'; import { bottom } from './bottom.js'; import { top } from './top.js'; import { breath } from './breath.js'; import { sides } from './sides.js'; import { gearbox } from './box.js'; import { rotary, radial } from './odd.js';
export function engine(key, cfg, paint, detail = 1) {
  setDetail(detail); const s = spec(key, cfg), kit = new Kit(paint);
  if (s.kind === 'piston') { bottom(kit, s); top(kit, s); } else if (s.kind === 'rotary') rotary(kit, s); else radial(kit, s);
  if (s.kind !== 'radial') { breath(kit, s); sides(kit, s); } gearbox(kit, s); kit.done(); return { s, kit };
}
