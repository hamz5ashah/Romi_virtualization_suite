import { useEffect, useMemo, useState } from 'react';
import { CommandPalette, type PaletteCommand } from './components/CommandPalette';
import { RomiHeartMark } from './components/RomiHeartMark';
import { RomiIcon, type RomiIconName } from './components/RomiIcons';
import {
  WIREFRAME_SPECS,
  countApprovedWireframes,
  type ApprovalState,
  type WireframeApproval,
} from './lib/status';
import type { DensityMode, ThemeMode } from './lib/tokens';
import { AboutPreviewView } from './views/AboutPreviewView';
import { ArchitectureView } from './views/ArchitectureView';
import { BrandIconsView } from './views/BrandIconsView';
import { StatusView } from './views/StatusView';
import { ThreatModelView } from './views/ThreatModelView';
import { TokensView } from './views/TokensView';
import { WireframesView } from './views/WireframesView';

type NavSection =
  | 'wireframes'
  | 'brand'
  | 'tokens'
  | 'architecture'
  | 'threat-model'
  | 'status'
  | 'about';

const STORAGE_KEY_APPROVALS = 'romi_m0_wireframe_approvals_v1';

interface NavItem {
  id: NavSection;
  label: string;
  icon: RomiIconName;
  meta: string;
}

const NAV_ITEMS: NavItem[] = [
  { id: 'wireframes', label: 'Wireframes (M0 Gate)', icon: 'wireframe', meta: '8 SVG' },
  { id: 'brand', label: 'Brand Mark & Icons', icon: 'brand', meta: '16–512 px' },
  { id: 'tokens', label: 'Tokens & Components', icon: 'tokens', meta: 'WCAG AA' },
  { id: 'architecture', label: 'Architecture & ADRs', icon: 'architecture', meta: '6 ADRs' },
  { id: 'threat-model', label: 'Threat Model v1', icon: 'shield', meta: 'Seccomp/WHP' },
  { id: 'status', label: 'Status & M0 Plan', icon: 'checklist', meta: '7/10 M0' },
  { id: 'about', label: 'About Developer', icon: 'person', meta: 'Sec. 4' },
];

export default function App() {
  const [section, setSection] = useState<NavSection>('wireframes');
  const [selectedWireframeId, setSelectedWireframeId] = useState<string>(WIREFRAME_SPECS[0].id);
  const [theme, setTheme] = useState<ThemeMode>('light');
  const [density, setDensity] = useState<DensityMode>('comfortable');
  const [paletteOpen, setPaletteOpen] = useState(false);

  const [approvals, setApprovals] = useState<Record<string, WireframeApproval>>(() => {
    try {
      const raw = localStorage.getItem(STORAGE_KEY_APPROVALS);
      if (raw) {
        return JSON.parse(raw) as Record<string, WireframeApproval>;
      }
    } catch {
      // Ignore storage errors
    }
    return {};
  });

  useEffect(() => {
    const root = document.documentElement;
    root.classList.remove('dark', 'high-contrast', 'density-compact');
    if (theme === 'dark') root.classList.add('dark');
    if (theme === 'high-contrast') root.classList.add('high-contrast');
    if (density === 'compact') root.classList.add('density-compact');
  }, [theme, density]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === 'p') {
        e.preventDefault();
        setPaletteOpen((v) => !v);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const handleUpdateApproval = (id: string, state: ApprovalState, note: string) => {
    setApprovals((prev) => {
      const next = { ...prev, [id]: { state, note } };
      try {
        localStorage.setItem(STORAGE_KEY_APPROVALS, JSON.stringify(next));
      } catch {
        // Ignore storage errors
      }
      return next;
    });
  };

  const approvalCounts = useMemo(() => countApprovedWireframes(approvals), [approvals]);

  const commands: PaletteCommand[] = useMemo(() => {
    const navCmds: PaletteCommand[] = NAV_ITEMS.map((item) => ({
      id: `nav-${item.id}`,
      category: 'Navigate',
      label: item.label,
      run: () => setSection(item.id),
    }));

    const wfCmds: PaletteCommand[] = WIREFRAME_SPECS.map((wf) => ({
      id: `wf-${wf.id}`,
      category: 'Wireframe',
      label: `Open wireframe: ${wf.title}`,
      run: () => {
        setSection('wireframes');
        setSelectedWireframeId(wf.id);
      },
    }));

    const prefCmds: PaletteCommand[] = [
      { id: 'theme-light', category: 'Appearance', label: 'Switch theme to Light', run: () => setTheme('light') },
      { id: 'theme-dark', category: 'Appearance', label: 'Switch theme to Dark', run: () => setTheme('dark') },
      { id: 'theme-hc', category: 'Appearance', label: 'Switch theme to High Contrast', run: () => setTheme('high-contrast') },
      { id: 'density-comf', category: 'Density', label: 'Set density to Comfortable (28 px)', run: () => setDensity('comfortable') },
      { id: 'density-comp', category: 'Density', label: 'Set density to Compact (24 px)', run: () => setDensity('compact') },
    ];

    return [...navCmds, ...wfCmds, ...prefCmds];
  }, []);

  const heartVariant = theme === 'light' ? 'color-light' : 'color-dark';

  return (
    <div
      className="flex flex-col h-screen w-screen overflow-hidden"
      style={{ backgroundColor: 'var(--romi-bg-canvas)', color: 'var(--romi-text-primary)' }}
    >
      {/* Clean single-row top bar */}
      <header
        className="flex items-center justify-between gap-4 px-4 h-[40px] border-b shrink-0"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="flex items-center gap-2 whitespace-nowrap shrink-0">
          <RomiHeartMark size={18} variant={heartVariant} />
          <span className="text-[14px] font-semibold tracking-tight" style={{ color: 'var(--romi-text-primary)' }}>
            Romi
          </span>
        </div>

        <nav aria-label="Primary sections" className="hidden xl:flex items-center gap-5 overflow-x-auto">
          {NAV_ITEMS.slice(0, 5).map((item) => {
            const active = section === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => setSection(item.id)}
                className="text-[12.5px] whitespace-nowrap shrink-0 py-1 cursor-pointer bg-transparent border-0"
                style={{
                  color: active ? 'var(--romi-accent-subtle-text)' : 'var(--romi-text-secondary)',
                  fontWeight: active ? 600 : 400,
                }}
              >
                {item.label}
              </button>
            );
          })}
        </nav>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={() => setPaletteOpen(true)}
            className="px-2.5 text-[12px] border rounded-[3px] inline-flex items-center gap-1.5 whitespace-nowrap shrink-0 cursor-pointer"
            style={{
              height: 'var(--romi-control-h)',
              backgroundColor: 'var(--romi-bg-subtle)',
              borderColor: 'var(--romi-border-strong)',
              color: 'var(--romi-text-primary)',
            }}
          >
            <RomiIcon name="command" size={16} />
            <span>Commands</span>
            <span className="text-[11px] font-mono-romi hidden sm:inline" style={{ color: 'var(--romi-text-muted)' }}>
              Ctrl+Shift+P
            </span>
          </button>
        </div>
      </header>

      {/* Main desktop split: Left sidebar + main viewport */}
      <div className="flex flex-1 min-h-0 overflow-hidden">
        {/* Left Navigation Tree (248px) */}
        <aside
          aria-label="M0 workspace tree"
          className="w-[248px] shrink-0 border-r flex flex-col justify-between overflow-y-auto"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div>
            <div
              className="px-3 py-2 text-[11px] font-semibold border-b"
              style={{ color: 'var(--romi-text-secondary)', borderColor: 'var(--romi-border)' }}
            >
              M0 · Foundation Deliverables
            </div>
            <ul className="m-0 p-0 list-none">
              {NAV_ITEMS.map((item) => {
                const active = section === item.id;
                return (
                  <li key={item.id}>
                    <button
                      type="button"
                      onClick={() => setSection(item.id)}
                      aria-current={active ? 'page' : undefined}
                      className="w-full text-left px-3 py-2 border-b flex items-center justify-between gap-2 cursor-pointer"
                      style={{
                        backgroundColor: active ? 'var(--romi-bg-selected)' : 'transparent',
                        borderColor: 'var(--romi-border)',
                        color: 'var(--romi-text-primary)',
                        boxShadow: active ? 'inset 2px 0 0 var(--romi-accent)' : 'none',
                      }}
                    >
                      <span className="inline-flex items-center gap-2 min-w-0">
                        <RomiIcon name={item.icon} size={16} />
                        <span className="text-[12.5px] truncate">{item.label}</span>
                      </span>
                      <span className="text-[11px] font-mono-romi shrink-0" style={{ color: 'var(--romi-text-muted)' }}>
                        {item.meta}
                      </span>
                    </button>
                  </li>
                );
              })}
            </ul>
          </div>

          {/* Compact Appearance & Density Switcher in sidebar footer */}
          <div className="p-3 border-t space-y-2.5" style={{ borderColor: 'var(--romi-border)', backgroundColor: 'var(--romi-bg-canvas)' }}>
            <div className="space-y-1">
              <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>
                Theme
              </div>
              <div className="grid grid-cols-3 border rounded-[3px] overflow-hidden" style={{ borderColor: 'var(--romi-border)' }}>
                {(
                  [
                    { id: 'light', label: 'Light' },
                    { id: 'dark', label: 'Dark' },
                    { id: 'high-contrast', label: 'High' },
                  ] as const
                ).map((opt) => (
                  <button
                    key={opt.id}
                    type="button"
                    onClick={() => setTheme(opt.id)}
                    aria-pressed={theme === opt.id}
                    className="py-1 text-[11px] whitespace-nowrap cursor-pointer"
                    style={{
                      backgroundColor: theme === opt.id ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                      color: 'var(--romi-text-primary)',
                      fontWeight: theme === opt.id ? 600 : 400,
                    }}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="space-y-1">
              <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>
                Density
              </div>
              <div className="grid grid-cols-2 border rounded-[3px] overflow-hidden" style={{ borderColor: 'var(--romi-border)' }}>
                {(
                  [
                    { id: 'comfortable', label: 'Comfortable' },
                    { id: 'compact', label: 'Compact' },
                  ] as const
                ).map((opt) => (
                  <button
                    key={opt.id}
                    type="button"
                    onClick={() => setDensity(opt.id)}
                    aria-pressed={density === opt.id}
                    className="py-1 text-[11px] whitespace-nowrap cursor-pointer"
                    style={{
                      backgroundColor: density === opt.id ? 'var(--romi-bg-selected)' : 'var(--romi-bg-surface)',
                      color: 'var(--romi-text-primary)',
                      fontWeight: density === opt.id ? 600 : 400,
                    }}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>
          </div>
        </aside>

        {/* Active View Surface */}
        <main className="flex-1 min-w-0 min-h-0 overflow-hidden">
          {section === 'wireframes' && (
            <WireframesView
              theme={theme}
              selectedId={selectedWireframeId}
              onSelectId={setSelectedWireframeId}
              approvals={approvals}
              onUpdateApproval={handleUpdateApproval}
            />
          )}
          {section === 'brand' && <BrandIconsView />}
          {section === 'tokens' && (
            <TokensView
              theme={theme}
              density={density}
              onChangeTheme={setTheme}
              onChangeDensity={setDensity}
            />
          )}
          {section === 'architecture' && <ArchitectureView theme={theme} />}
          {section === 'threat-model' && <ThreatModelView />}
          {section === 'status' && <StatusView />}
          {section === 'about' && <AboutPreviewView theme={theme} />}
        </main>
      </div>

      {/* Quiet real-state footer */}
      <footer
        className="flex items-center justify-between gap-4 px-4 h-[26px] border-t text-[11px] shrink-0"
        style={{ backgroundColor: 'var(--romi-bg-subtle)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}
      >
        <div className="flex items-center gap-3 font-mono-romi truncate">
          <span>Milestone: M0 Foundation</span>
          <span aria-hidden="true">·</span>
          <span>
            Wireframes: {approvalCounts.approved} / {approvalCounts.total} approved
          </span>
          <span aria-hidden="true">·</span>
          <span>KVM/WHP/Rust: Blocked in gVisor sandbox</span>
        </div>
        <div className="whitespace-nowrap shrink-0">
          © {new Date().getFullYear()} Syed Hamza Ali Shah
        </div>
      </footer>

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        commands={commands}
      />
    </div>
  );
}
