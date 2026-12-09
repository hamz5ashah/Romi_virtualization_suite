import { useEffect, useMemo, useState } from 'react';
import { CommandPalette, type PaletteCommand } from './components/CommandPalette';
import { RomiHeartMark } from './components/RomiHeartMark';
import { RomiIcon, type RomiIconName } from './components/RomiIcons';
import { M0_ADRS } from './data/architecture';
import {
  WIREFRAME_SPECS,
  countApprovedWireframes,
  type ApprovalState,
  type WireframeApproval,
} from './lib/status';
import { THEME_PALETTES, type DensityMode, type ThemeMode } from './lib/tokens';
import { AboutPreviewView } from './views/AboutPreviewView';
import { ArchitectureView } from './views/ArchitectureView';
import { BrandIconsView } from './views/BrandIconsView';
import { StatusView } from './views/StatusView';
import { ThreatModelView } from './views/ThreatModelView';
import { TokensView } from './views/TokensView';
import { WireframesView } from './views/WireframesView';

type SectionId =
  | 'wireframes'
  | 'brand'
  | 'tokens'
  | 'architecture'
  | 'threat-model'
  | 'status'
  | 'about';

const APPROVAL_STORAGE_KEY = 'romi_m0_wireframe_approvals_v2';

function loadInitialApprovals(): Record<string, WireframeApproval> {
  try {
    const raw = localStorage.getItem(APPROVAL_STORAGE_KEY);
    if (raw) return JSON.parse(raw) as Record<string, WireframeApproval>;
  } catch {
    // Ignore storage read errors in restricted frames
  }
  return {};
}

export default function App() {
  const [section, setSection] = useState<SectionId>('wireframes');
  const [selectedWireframeId, setSelectedWireframeId] = useState<string>(WIREFRAME_SPECS[0].id);
  const [theme, setTheme] = useState<ThemeMode>('light');
  const [density, setDensity] = useState<DensityMode>('comfortable');
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [approvals, setApprovals] = useState<Record<string, WireframeApproval>>(loadInitialApprovals);

  const approvalSummary = countApprovedWireframes(approvals);

  useEffect(() => {
    const root = document.documentElement;
    root.classList.remove('dark', 'high-contrast', 'density-compact');
    if (theme === 'dark') root.classList.add('dark');
    if (theme === 'high-contrast') root.classList.add('high-contrast');
    if (density === 'compact') root.classList.add('density-compact');
  }, [theme, density]);

  useEffect(() => {
    try {
      localStorage.setItem(APPROVAL_STORAGE_KEY, JSON.stringify(approvals));
    } catch {
      // Ignore storage write errors
    }
  }, [approvals]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setPaletteOpen((open) => !open);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const handleUpdateApproval = (id: string, state: ApprovalState, note: string) => {
    setApprovals((prev) => ({
      ...prev,
      [id]: { state, note },
    }));
  };

  const navItems: Array<{ id: SectionId; label: string; icon: RomiIconName; meta: string }> = [
    { id: 'wireframes', label: 'Wireframes', icon: 'wireframe', meta: `${approvalSummary.approved}/${approvalSummary.total}` },
    { id: 'brand', label: 'Brand & Icons', icon: 'brand', meta: '8 SVGs' },
    { id: 'tokens', label: 'Design Tokens', icon: 'tokens', meta: 'AA + 3:1' },
    { id: 'architecture', label: 'Architecture & ADRs', icon: 'architecture', meta: `${M0_ADRS.length} ADRs` },
    { id: 'threat-model', label: 'Threat Model v1', icon: 'shield', meta: 'v1.md' },
    { id: 'status', label: 'Status & M0 Plan', icon: 'checklist', meta: 'M0-06 IP' },
    { id: 'about', label: 'About Developer', icon: 'person', meta: 'Sec 4' },
  ];

  const paletteCommands: PaletteCommand[] = useMemo(
    () => [
      ...navItems.map((n) => ({
        id: `nav-${n.id}`,
        category: 'View',
        label: `Open ${n.label}`,
        run: () => setSection(n.id),
      })),
      ...WIREFRAME_SPECS.map((wf, idx) => ({
        id: `wf-${wf.id}`,
        category: 'Wireframe',
        label: `${idx + 1}. ${wf.title} (${wf.dimensions})`,
        run: () => {
          setSection('wireframes');
          setSelectedWireframeId(wf.id);
        },
      })),
      ...(['light', 'dark', 'high-contrast'] as ThemeMode[]).map((t) => ({
        id: `theme-${t}`,
        category: 'Theme',
        label: `Switch theme to ${THEME_PALETTES[t].name}`,
        run: () => setTheme(t),
      })),
      {
        id: 'density-comfortable',
        category: 'Density',
        label: 'Set density to Comfortable (28 px)',
        run: () => setDensity('comfortable'),
      },
      {
        id: 'density-compact',
        category: 'Density',
        label: 'Set density to Compact (24 px)',
        run: () => setDensity('compact'),
      },
    ],
    [approvalSummary.approved, approvalSummary.total]
  );

  const heartVariant = theme === 'light' ? 'color-light' : 'color-dark';

  return (
    <div
      className="h-screen w-screen flex flex-col overflow-hidden select-none"
      style={{ backgroundColor: 'var(--romi-bg-canvas)', color: 'var(--romi-text-primary)' }}
    >
      {/* Top Desktop Application Bar */}
      <header
        className="h-[38px] shrink-0 px-3 border-b flex items-center justify-between gap-3"
        style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
      >
        <div className="flex items-center gap-2 min-w-0">
          <RomiHeartMark size={20} variant={heartVariant} detail="small" />
          <span className="text-[13.5px] font-semibold tracking-tight whitespace-nowrap">Romi</span>
          <span className="text-[12px] truncate" style={{ color: 'var(--romi-text-muted)' }}>
            M0 Design Studio · tools/design-studio/
          </span>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={() => setPaletteOpen(true)}
            className="inline-flex items-center gap-2 px-2.5 h-[26px] border rounded-[3px] text-[12px] cursor-pointer"
            style={{
              backgroundColor: 'var(--romi-bg-subtle)',
              borderColor: 'var(--romi-control-border)',
              color: 'var(--romi-text-secondary)',
            }}
            aria-label="Open command palette"
          >
            <RomiIcon name="command" size={16} />
            <span className="hidden sm:inline">Command Palette</span>
            <span className="font-mono-romi text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
              Ctrl+K
            </span>
          </button>

          <select
            aria-label="Select color theme"
            value={theme}
            onChange={(e) => setTheme(e.target.value as ThemeMode)}
            className="h-[26px] px-2 border rounded-[3px] text-[12px]"
            style={{
              backgroundColor: 'var(--romi-bg-surface)',
              borderColor: 'var(--romi-control-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            <option value="light">Light</option>
            <option value="dark">Dark</option>
            <option value="high-contrast">High Contrast</option>
          </select>

          <select
            aria-label="Select layout density"
            value={density}
            onChange={(e) => setDensity(e.target.value as DensityMode)}
            className="h-[26px] px-2 border rounded-[3px] text-[12px]"
            style={{
              backgroundColor: 'var(--romi-bg-surface)',
              borderColor: 'var(--romi-control-border)',
              color: 'var(--romi-text-primary)',
            }}
          >
            <option value="comfortable">Comfortable</option>
            <option value="compact">Compact</option>
          </select>
        </div>
      </header>

      {/* Main Split Workspace */}
      <div className="flex-1 min-h-0 flex">
        {/* Left Navigation Sidebar */}
        <nav
          className="w-[248px] shrink-0 border-r flex flex-col justify-between min-h-0"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
          aria-label="Primary sections"
        >
          <div className="py-1.5 overflow-y-auto">
            <div className="px-3 py-1 text-[11px] font-semibold uppercase tracking-wide" style={{ color: 'var(--romi-text-muted)' }}>
              M0 Deliverables
            </div>
            {navItems.map((item) => {
              const active = section === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setSection(item.id)}
                  aria-current={active ? 'page' : undefined}
                  className="w-full px-3 py-1.5 flex items-center justify-between gap-2 text-[12.5px] cursor-pointer text-left"
                  style={{
                    backgroundColor: active ? 'var(--romi-bg-selected)' : 'transparent',
                    color: 'var(--romi-text-primary)',
                    borderLeft: active ? '3px solid var(--romi-accent)' : '3px solid transparent',
                  }}
                >
                  <span className="flex items-center gap-2 min-w-0">
                    <RomiIcon name={item.icon} size={16} />
                    <span className="truncate">{item.label}</span>
                  </span>
                  <span className="text-[11px] font-mono-romi shrink-0" style={{ color: 'var(--romi-text-muted)' }}>
                    {item.meta}
                  </span>
                </button>
              );
            })}
          </div>

          <div
            className="p-3 border-t text-[11px] space-y-1"
            style={{ borderColor: 'var(--romi-border)', backgroundColor: 'var(--romi-bg-subtle)', color: 'var(--romi-text-secondary)' }}
          >
            <div className="font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
              Option A / CI Handoff Status
            </div>
            <div>M0-06 Wireframes: In progress (awaiting sign-off)</div>
            <div>M0-08 romi-hv: In progress (CI green pending)</div>
            <div>M0-09/10 KVM &amp; WHP: Blocked (awaiting virt-probe)</div>
          </div>
        </nav>

        {/* Active View Content */}
        <main className="flex-1 min-w-0 min-h-0 overflow-hidden select-text">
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

      {/* Bottom Status Bar */}
      <footer
        className="h-[24px] shrink-0 px-3 border-t flex items-center justify-between gap-4 text-[11px]"
        style={{ backgroundColor: 'var(--romi-bg-subtle)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-secondary)' }}
      >
        <div className="flex items-center gap-3 min-w-0 truncate">
          <span>
            M0-06 Gate: <strong style={{ color: 'var(--romi-text-primary)' }}>{approvalSummary.approved}/{approvalSummary.total} approved</strong>
          </span>
          <span className="hidden md:inline">|</span>
          <span className="hidden md:inline">
            Theme: <strong style={{ color: 'var(--romi-text-primary)' }}>{THEME_PALETTES[theme].name}</strong> ({density})
          </span>
          <span className="hidden lg:inline">|</span>
          <span className="hidden lg:inline">System fonts only · Zero network calls</span>
        </div>

        <div className="font-mono-romi shrink-0" style={{ color: 'var(--romi-text-muted)' }}>
          © 2026 Syed Hamza Ali Shah
        </div>
      </footer>

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        commands={paletteCommands}
      />
    </div>
  );
}
