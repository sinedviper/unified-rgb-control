// Sample data from section 8 of the brief. "Тихий вечер" is added to test Cyrillic names.
// Effect lists per device other than the Air75 V3 are placeholders: the app must fill them from the device.
export const KEY_FX = ['Static','Breathing','Color cycle','Rainbow','Wave','Vertical wave','Ripple','Fountain','Galaxy','Rotation','Rain','Flowers','Diagonal','Windmill','Staircase','Single point','Grid','Flowing light'];
export const ALL_FX = [...KEY_FX, 'Flashing','Double flash','Marquee','Meteor'];
export const NO_COLOR = ['Rainbow','Color cycle'];
export const NO_SPEED = ['Static'];
export const APP_DRAWN = ['Meteor','Marquee'];
export const DEVICES = [
  { id:'gpu', kind:'gpu', name:'Gigabyte GeForce RTX 5070 Ti Eagle OC ICE', short:'RTX 5070 Ti Eagle OC ICE', vendor:'Gigabyte', fx:['Static','Breathing','Color cycle','Flashing','Double flash'], zones:[{ id:'gpu' }] },
  { id:'msi', kind:'board', name:'MSI MYSTIC LIGHT', vendor:'MSI', fx:['Static','Breathing','Color cycle','Rainbow','Flashing','Marquee','Meteor'], zones:[{ id:'j1', name:'JARGB 1' },{ id:'j2', name:'JARGB 2' },{ id:'j3', name:'JARGB 3' }] },
  { id:'mouse', kind:'mouse', name:'PRO 2 LIGHTSPEED', vendor:'Logitech', fx:['Static','Breathing','Color cycle'], zones:[{ id:'mouse' }] },
  { id:'kb', kind:'keyboard', name:'Air75 V3', vendor:'NuPhy', fx:KEY_FX, zones:[{ id:'keys', name:'Keys' },{ id:'side', name:'Side lights', fx:['Static','Breathing','Rainbow','Flowing light'] }] },
  { id:'ram', kind:'ram', name:'G Skill Intl memory', vendor:'via MSI Center', fx:['Static','Breathing','Color cycle'], zones:[{ id:'ram' }] },
];
export const ZONES = DEVICES.flatMap(d => d.zones.map(z => ({ ...z, dev:d })));
const all = (effect, color, over = {}) => Object.fromEntries(ZONES.map(z => [z.id, { effect, color, brightness:100, speed:50, ...over[z.id] }]));
export const THEMES = [
  { id:'blue', name:'Arctic Blue', accent:'#78d2ff', pic:'arctic', wall:'w_ridge', animated:true, fan:'none', lights:all('Static','#78d2ff') },
  { id:'red', name:'Red Night', accent:'#e00000', pic:'red', wall:'w_moon', animated:true, fan:'none', lights:all('Static','#ff0000',{ keys:{ effect:'Wave' }, side:{ effect:'Flowing light' } }) },
  { id:'quiet', name:'Тихий вечер', accent:'#ffb867', pic:'quiet', wall:'w_dunes', fan:'silent', lights:all('Breathing','#ffc27a') },
];
export const PALETTE = ['#ffffff','#78d2ff','#003cff','#8c00ff','#ff0000','#ff5a00','#00ff3c'];
export const FANS = [
  { id:'cpu', name:'CPU Fan 1', rpm:0, min:20, safe:true }, { id:'pump', name:'PUMP SYS Fan 1', rpm:3116, min:50, safe:true },
  { id:'s1', name:'SYS Fan 1', rpm:848, min:20 }, { id:'s2', name:'SYS Fan 2', rpm:0, min:20 }, { id:'s3', name:'SYS Fan 3', rpm:861, min:20 },
];
const c = (...p) => ({ mode:'curve', fixed:60, pts:p });
const msi = { cpu:c([0,20],[45,35],[65,70],[80,100]), pump:c([60,59],[70,70],[80,80],[92,100]), s1:c([40,30],[57,40],[70,59],[90,89]), s2:c([40,50],[55,70],[70,90],[85,100]), s3:c([40,30],[60,41],[70,59],[90,100]) };
const shift = k => Object.fromEntries(Object.entries(msi).map(([id, f]) => [id, { ...f, pts:f.pts.map(([t, s], i) => [t, i === 3 && FANS.find(x => x.id === id).safe ? 100 : Math.max(FANS.find(x => x.id === id).min, Math.min(100, s + k))]) }]));
export const FAN_PROFILES = [
  { id:'msi', name:'MSI Center', builtin:true, fans:msi }, { id:'silent', name:'Silent', builtin:true, fans:shift(-12) },
  { id:'balanced', name:'Balanced', builtin:true, fans:shift(4) }, { id:'perf', name:'Performance', builtin:true, fans:shift(20) }, { id:'own', name:'My fans', fans:shift(-4) },
];
export const speedAt = (pts, t) => { if (t <= pts[0][0]) return pts[0][1]; for (let i = 1; i < pts.length; i++) if (t <= pts[i][0]) { const [a, b] = pts[i-1], [x, y] = pts[i]; return Math.round(b + (y - b) * (t - a) / (x - a || 1)); } return pts[pts.length-1][1]; };
export const READINGS = { 'CPU load':'14%','CPU temperature':'50 °C','GPU load':'1%','GPU temperature':'38 °C','GPU memory':'17%','RAM':'49%','Disk use':'92%','Disk temperature':'39 °C','Pump speed':'3116 rpm','Fan speed':'848 rpm' };
export const LAYERS = [
  { id:2, reading:'GPU load', label:'GPU', x:214, y:412, size:8, color:'#ffffff', align:'left', bold:true },
  { id:1, reading:'CPU load', label:'CPU', x:28, y:412, size:8, color:'#ffffff', align:'left', bold:true },
];
export const WALLS = [
  { id:'w_ridge', name:'Frozen ridge', type:'Picture', res:'3840 × 2160' }, { id:'w_moon', name:'Red moon', type:'Picture', res:'3840 × 2160' }, { id:'w_mars', name:'Mars', type:'Video', we:true }, { id:'w_dunes', name:'Вечерние дюны', type:'Picture', res:'2560 × 1440' },
  { id:'w_night', name:'Night drive', type:'Scene', we:true }, { id:'w_forest', name:'Forest fog', type:'Scene', we:true }, { id:'w_white', name:'White peaks', type:'Picture', res:'3840 × 2160' }, { id:'w_violet', name:'Violet hour', type:'Web', we:true }, { id:'w_sea', name:'Low tide', type:'Video', we:true },
];
export const LINKS = [
  { name:'Gigabyte graphics card', state:'Connected' }, { name:'MSI motherboard', state:'Connected' }, { name:'Logitech mouse', state:'Connected' }, { name:'NuPhy keyboard', state:'Connected' },
  { name:'Memory via MSI Center', state:'Connected', act:'Remove permission' }, { name:'Ocypus LCD', state:'Connected' }, { name:'OpenRGB', state:'Not connected', note:'Optional. Only for devices this app cannot control itself.' },
];
