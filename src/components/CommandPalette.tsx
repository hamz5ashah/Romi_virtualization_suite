import { useEffect, useRef, useState } from 'react';
import { RomiIcon } from './RomiIcons';

export interface PaletteCommand {
  id: string;
  label: string;
  category: string;
  shortcut?: string;
  run: () => void;
}

interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
  commands: PaletteCommand[];
}

export function CommandPalette({ open, onClose, commands }: CommandPaletteProps) {
  const [query, setQuery] = useState('');
  const [activeIndex, setActiveIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) {
      setQuery('');
      setActiveIndex(0);
      setTimeout(() => inputRef.current?.focus(), 10);
    }
  }, [open]);

  if (!open) return null;

  const q = query.trim().toLowerCase();
  const filtered = commands.filter(
    (c) =>
      !q ||
      c.label.toLowerCase().includes(q) ||
      c.category.toLowerCase().includes(q)
  );

  const clampedIdx = Math.min(activeIndex, Math.max(0, filtered.length - 1));

  const execute = (cmd: PaletteCommand | undefined) => {
    if (!cmd) return;
    cmd.run();
    onClose();
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center pt-16 px-4"
      style={{ backgroundColor: 'rgba(0, 0, 0, 0.45)' }}
      role="dialog"
      aria-modal="true"
      aria-label="Command palette"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="w-full max-w-[540px] border rounded-[4px] overflow-hidden"
        style={{
          backgroundColor: 'var(--romi-bg-elevated)',
          borderColor: 'var(--romi-border-strong)',
          boxShadow: '0 8px 24px rgba(0, 0, 0, 0.28)',
        }}
      >
        <div
          className="flex items-center gap-2 px-3 py-2 border-b"
          style={{ borderColor: 'var(--romi-border)' }}
        >
          <RomiIcon name="search" size={16} />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setActiveIndex(0);
            }}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                e.preventDefault();
                onClose();
              } else if (e.key === 'ArrowDown') {
                e.preventDefault();
                setActiveIndex((i) => Math.min(i + 1, Math.max(0, filtered.length - 1)));
              } else if (e.key === 'ArrowUp') {
                e.preventDefault();
                setActiveIndex((i) => Math.max(0, i - 1));
              } else if (e.key === 'Enter') {
                e.preventDefault();
                execute(filtered[clampedIdx]);
              }
            }}
            placeholder="Type a command, wireframe, theme, or section..."
            aria-label="Search commands"
            className="flex-1 bg-transparent border-0 outline-none text-[13px]"
            style={{ color: 'var(--romi-text-primary)' }}
          />
          <button
            type="button"
            onClick={onClose}
            aria-label="Close command palette"
            className="p-1 rounded-[2px] cursor-pointer"
            style={{ color: 'var(--romi-text-muted)' }}
          >
            <RomiIcon name="close" size={16} />
          </button>
        </div>

        <div className="max-h-[320px] overflow-y-auto" role="listbox" aria-label="Matching commands">
          {filtered.length === 0 ? (
            <div className="px-4 py-6 text-center text-[12px]" style={{ color: 'var(--romi-text-muted)' }}>
              No matching commands.
            </div>
          ) : (
            filtered.map((cmd, idx) => {
              const selected = idx === clampedIdx;
              return (
                <button
                  key={cmd.id}
                  type="button"
                  role="option"
                  aria-selected={selected}
                  onMouseEnter={() => setActiveIndex(idx)}
                  onClick={() => execute(cmd)}
                  className="w-full text-left px-3 py-2 flex items-center justify-between gap-3 border-b last:border-b-0 cursor-pointer"
                  style={{
                    backgroundColor: selected ? 'var(--romi-bg-selected)' : 'transparent',
                    borderColor: 'var(--romi-border)',
                  }}
                >
                  <div className="min-w-0">
                    <span className="text-[11px] mr-2" style={{ color: 'var(--romi-text-muted)' }}>
                      {cmd.category}
                    </span>
                    <span className="text-[12.5px]" style={{ color: 'var(--romi-text-primary)' }}>
                      {cmd.label}
                    </span>
                  </div>
                  {cmd.shortcut && (
                    <span className="text-[11px] font-mono-romi shrink-0" style={{ color: 'var(--romi-text-muted)' }}>
                      {cmd.shortcut}
                    </span>
                  )}
                </button>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
}
