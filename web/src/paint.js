// Every car stands on its own paint: the housing round the glass is moulded in it.
const BY = { a3: '#b3202c', rs3: '#2c8f3c', s1: '#eceae3', audiv8: '#c9cdd0', rs5: '#7a1f2b', 2: '#1b56b5', golfvr6: '#5b1f56', corradovr6: '#a3142a', borav5: '#16407a',
  ek9: '#f2f1ea', ep3: '#d8262c', fk8: '#f2f1ea', nsx: '#c4161c', 5: '#f3efe2', lfax: '#e8b417', ae86: '#f1f0ea', 9: '#c4161c', '2jzst': '#f26a1b', 7: '#d40f1a', f2007: '#c00d1e', sf25: '#b80a1c', r25: '#ffd200', mp44: '#f4f2ec',
  aven: '#f07a00', 6: '#e9c400', hura: '#7fb81e', diablo: '#5a2a86', countach: '#c8102e', 4: '#c8102e', 488: '#c8102e', pista: '#c8102e', enzo: '#c8102e', f40: '#c8102e', f355: '#c8102e', '250cal': '#8e1020', f50gt: '#f2c400', lafe: '#d9b300', fxxk: '#c8102e',
  r34: '#23479e', r35: '#8d9196', r390: '#c9252d', s15: '#2f7fc1', fd370z: '#d64a1e', titan: '#6d2020', '787b': '#f0641e', rx7: '#d9241f', rx7fc: '#eeeade', gdb: '#1c4aa6', '22b': '#1c4aa6', gv: '#1c4aa6', vt15r: '#1c4aa6', evo7: '#cf1f26',
  1: '#1f6f5c', 930: '#7b1e25', '993gt2': '#c7cbd0', '996gt1': '#e9e6dd', '997rs4': '#f1f0ea', '991rs': '#8e4bb0', gt3: '#2f8fc4', gt2rs: '#a4a8ac', 917: '#6db3d9', 918: '#a7abb0', cgt: '#b9bdc1', crs27: '#f3f2ec', singer: '#e4793a',
  0: '#2f8f4a', b48: '#2458a8', '330i': '#7d848b', bmwv8: '#1d3f8f', e36m3: '#7a1f6e', e60m5: '#1f3b73', e92m3: '#c22a2a', m3gtr: '#dfe3e6', amggt: '#e3c01c', a45: '#e7c51d', c63bs: '#b6181e', clkgtr: '#c5c9cd', e63: '#44484d', sl65: '#2a2c30', w154: '#c5c9cd', actros: '#1c4e94',
  3: '#e04f14', gt350r: '#1d4fa8', gt500: '#2a6f3a', gt40: '#7fb7dc', fordgt: '#1d4fa8', focus3: '#1f6fb3', escrs: '#f1f0ea', rs200: '#f1f0ea', hoonrs: '#23262b', hoonitruck: '#23262b', raptor: '#d1561b', f450: '#7d1d20', rtr: '#8a8f94', boneshaker: '#b5161c',
  8: '#5b2b86', challenger: '#f0641e', charger: '#b5161c', viper: '#1c4aa6', fdviper: '#7a1016', c7: '#f0c400', chevyss: '#2f7a3a', z28: '#e07a18', ct5v: '#2a2c30', pro2: '#e2521a', t100: '#c9252d', funco: '#2f8fc4',
  p1: '#ff8000', mf1: '#ff8000', senna: '#ff8000', one1: '#c9cdd0', veyron: '#1766b0', zonda: '#8b949c', zondar: '#2b2e33', vulcan: '#1d6b4a', valk: '#1d6b4a', valhalla: '#9bbf1c', db11: '#6f7c88', xj220: '#aab4c4', ftype: '#a51a20', bentss: '#14543a', conti: '#14543a', speed12: '#5b2b86', giulia: '#9c1420', ab500: '#d9d5c8', deltas4: '#f1efe6', p205: '#c9ccd0', gts: '#0f3e8c', atomv8: '#e04f14', d8gto: '#e08a1e', merlin: '#5c6b45', wildcat: '#3d5a80', pete: '#7a1f2b', ironknight: '#2a2c30' };
export function paint(key) {
  const c = BY[key] || '#c2452d', v = [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
  const l = v.map((x) => ((x /= 255) <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)), y = 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
  return { color: c, dark: 1.05 / (y + 0.05) >= (y + 0.05) / 0.05 }; // white or black on it: always 4.5 to 1 or better
}
