import React, { useEffect, useRef, useState } from 'react';
import { House, SwatchBook, Images, Fan, Cable, Settings as Gear, Check, LoaderCircle } from 'lucide-react';
import { THEMES, ZONES } from './data.js';
import * as P from './pages.jsx';
import { Message, Button, TitleBar } from './ui.jsx';
import { reduced } from './lamps.jsx';
const NAV = [['home', 'Home', House], ['themes', 'Themes', SwatchBook], ['wallpapers', 'Wallpapers', Images], ['fans', 'Fans', Fan], ['devices', 'Devices', Cable], ['settings', 'Settings', Gear]];
const PAGE = { home: P.Home, themes: P.Themes, edit: P.ThemeEditor, wallpapers: P.Wallpapers, fans: P.Fans, devices: P.Devices, mouse: P.MousePage, settings: P.Settings };
const PARTIAL = { kind: 'warn', title: 'Red Night is on, but the keyboard did not answer', body: 'Air75 V3 is probably asleep. Press a key to wake it, then try again.', retry: true };

/* init: { page, tab, active, accent, scene, target, layer, sub, fan, hover, dialog } opens the prototype in one exact state */
export function App({ init = {}, width, height, desk = 'w_ridge', white }) {
  const first = init.active || (document.documentElement.dataset.theme || 'blue').split('-')[0], sc = init.scene;
  const [page, setPage] = useState(init.page || 'home'), [tab, setTab] = useState(init.tab || 'lighting'), [themes, setThemes] = useState(sc === 'empty-themes' ? [] : THEMES);
  const [actId, setAct] = useState(first), [editId, setEdit] = useState(init.edit || first), [dlg, setDlg] = useState(init.dialog ? { kind: init.dialog, item: THEMES[1], busy: sc === 'importing' } : null);
  const [toast, setToast] = useState(sc === 'partial' ? PARTIAL : null), [autostart, setAutostart] = useState(true), [saved, setSaved] = useState(null), [justSaved, setJust] = useState(false), [glass, setGlassV] = useState(.4);
  const [busy, setBusy] = useState(sc === 'applying' ? 'red' : null), [lampState, setLS] = useState(sc === 'applying' ? { mouse: 'wait', keys: 'wait', side: 'wait', ram: 'wait' } : sc === 'partial' ? { keys: 'gone', side: 'gone' } : {});
  const [dirty, setDirty] = useState(sc === 'unsaved'), timers = useRef([]), root = document.documentElement;
  useEffect(() => { if (init.accent) root.style.setProperty('--windows-accent', init.accent); return () => timers.current.forEach(clearTimeout); }, []);
  const [max, setMax] = useState(!!init.maximized);
  const active = themes.find(t => t.id === actId), editing = themes.find(t => t.id === editId) || active || THEMES[0];
  const apply = id => { // each lamp comes on when its device has confirmed. The prototype stands in 160 ms per device.
    const t = themes.find(x => x.id === id), step = reduced() ? 0 : 160; setToast(null); setBusy(id); setAct(id); setEdit(id); setDirty(false); setLS(Object.fromEntries(ZONES.map(z => [z.id, 'wait'])));
    ZONES.forEach((z, i) => timers.current.push(setTimeout(() => setLS(l => ({ ...l, [z.id]: undefined })), step * (i + 1))));
    timers.current.push(setTimeout(() => root.style.setProperty('--windows-accent', t.accent), step * 4), setTimeout(() => { setBusy(null); setToast({ kind: 'ok', title: `${t.name} is on` }); }, step * 9), setTimeout(() => setToast(null), step * 9 + 4000));
  };
  const s = { init, themes, active, editing, tab, busy, lampState, autostart, setAutostart, dirtyLights: dirty, justSaved, glass,
    go: setPage, edit: (id, t) => { setEdit(id); setTab(t); setPage('edit'); setJust(false); }, setEditing: setEdit, apply, dialog: (kind, item) => setDlg({ kind, item }), closeDialog: () => setDlg(null),
    toast: t => { setToast(t); timers.current.push(setTimeout(() => setToast(null), 4000)); },
    setLights: (id, zones, p) => { if (!dirty) setSaved(themes); setDirty(true); setJust(false); setThemes(themes.map(t => t.id !== id ? t : { ...t, lights: { ...t.lights, ...Object.fromEntries(zones.map(z => [z, { ...t.lights[z], ...p }])) } })); },
    undoLights: () => { if (saved) setThemes(saved); setDirty(false); }, saveLights: () => { setDirty(false); setJust(true); },
    remove: x => { if (x.lights) { setThemes(themes.filter(t => t.id !== x.id)); setPage('themes'); } }, rename: (x, name) => setThemes(themes.map(t => t.id === x.id ? { ...t, name } : t)),
    create: name => { const id = 't' + Date.now(), b = active || THEMES[0]; setThemes([...themes, { ...b, id, name }]); setAct(id); setEdit(id); setTab('display'); setPage('edit'); },
    setGlass: v => { setGlassV(v); root.style.setProperty('--glass', v); }, setSolid: v => { root.style.removeProperty('--glass'); v ? root.dataset.window = 'solid' : delete root.dataset.window; if (!v) root.style.setProperty('--glass', glass); } };
  const Page = PAGE[page], cur = { edit: 'themes', mouse: 'devices' }[page] || page;
  const Nav = ([id, l, I]) => <button key={id} type="button" aria-current={cur === id ? 'page' : undefined} onClick={() => setPage(id)}><I className="ic" />{l}</button>;
  return <div className={'mock' + (white ? ' white' : '')} style={{ width: width || '100vw', height: height || '100vh' }}><div className="desk" style={{ backgroundImage: `url(${globalThis.URGB_IMG?.[active?.wall || desk]})` }} />
    <div className="app"><TitleBar icon={globalThis.URGB_IMG?.appicon} maximized={max} onMaximize={() => setMax(!max)} onMinimize={() => {}} onClose={() => s.toast({ kind: 'info', title: 'The app keeps running in the tray', body: 'In the real app the window is hidden now.' })} /><nav className="rail" aria-label="Pages">{NAV.slice(0, 5).map(Nav)}<span className="sp" />{Nav(NAV[5])}</nav><main className="main"><Page s={s} key={page} />
      {toast && <Message className="toast" kind={toast.kind} title={toast.title} onClose={() => setToast(null)} action={toast.retry && <Button size="sm" onClick={() => { setLS({}); setToast({ kind: 'ok', title: 'Air75 V3 has the new lights' }); }}>Try the keyboard again</Button>}>{toast.body}</Message>}
      {busy && <Message className="toast" kind="busy" title={`Applying ${active.name}`}>{ZONES.filter(z => !lampState[z.id]).length} of {ZONES.length} lights have answered</Message>}</main>
      {dlg && <P.Dialogs d={dlg} s={s} />}</div></div>;
}
/* Idea, not part of the main design: a quick panel for the tray icon */
export function TrayPanel() {
  const [a, set] = useState('red'), t = THEMES.find(x => x.id === a);
  return <div className="demo" style={{ display: 'grid', placeItems: 'center' }}><div className="card" style={{ width: 340, background: 'var(--popover)', boxShadow: 'var(--shadow-pop)', padding: 12 }}><div className="vstack">{THEMES.map(x => <button key={x.id} type="button" className="tsw" aria-pressed={x.id === a} onClick={() => set(x.id)}><LcdMini t={x} /><span className="grow vstack" style={{ gap: 6 }}><span className="hstack"><span className="lab grow">{x.name}</span>{x.id === a && <Check className="ic" />}</span><RigMini t={x} /></span></button>)}
    <div className="hstack tn small" style={{ padding: '8px 6px 2px', justifyContent: 'space-between' }}><span><span className="muted">CPU</span> 50 °C</span><span><span className="muted">GPU</span> 38 °C</span><span><span className="muted">Pump</span> 3116 rpm</span></div><div className="hstack"><Button size="sm" className="grow">Open</Button><Button size="sm" variant="ghost">Quit</Button></div></div></div></div>;
}
import { Lcd as L0, RigStrip as RigMini0 } from './parts.jsx';
const LcdMini = ({ t }) => <L0 theme={t} noText />, RigMini = ({ t }) => <RigMini0 lights={t.lights} />;
