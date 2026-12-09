import { useState } from 'react';
import { RomiHeartMark } from '../components/RomiHeartMark';
import {
  DEVELOPER_FIXED,
  EMPTY_ABOUT_TOML,
  getInitialsMonogram,
  getVisibleOptionalSections,
  parseAboutToml,
} from '../lib/about';
import type { ThemeMode } from '../lib/tokens';

interface AboutPreviewViewProps {
  theme: ThemeMode;
}

export function AboutPreviewView({ theme }: AboutPreviewViewProps) {
  const [tomlText, setTomlText] = useState(EMPTY_ABOUT_TOML);
  const parsed = parseAboutToml(tomlText);
  const visibleSections = getVisibleOptionalSections(parsed);
  const initials = getInitialsMonogram(DEVELOPER_FIXED.name);
  const heartVariant = theme === 'light' ? 'color-light' : 'color-dark';

  const linkEntries = [
    { label: 'GitHub', value: parsed.links.github },
    { label: 'LinkedIn', value: parsed.links.linkedin },
    { label: 'Website', value: parsed.links.website },
    { label: 'Email', value: parsed.links.email },
  ].filter((l) => l.value.trim().length > 0);

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5">
      <div className="pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <h2 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          About the Developer — Exact Section 4 Renderer &amp; about.toml Validator
        </h2>
        <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
          Strictly about Syed Hamza Ali Shah (no product description or version). Plain layout with no cards or badges; empty about.toml fields remain completely hidden.
        </p>
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-12 gap-4 items-start">
        {/* Exact About Window Preview */}
        <section
          className="xl:col-span-6 border rounded-[3px] overflow-hidden"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-control-border)' }}
          aria-label="About the Developer dialog preview"
        >
          {/* Native Dialog Title Bar */}
          <div
            className="px-3 py-1.5 border-b flex items-center justify-between text-[12px]"
            style={{ backgroundColor: 'var(--romi-bg-subtle)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            <div className="flex items-center gap-2">
              <RomiHeartMark size={16} variant={heartVariant} detail="small" />
              <span className="font-medium">About the Developer</span>
            </div>
            <span className="text-[11px] font-mono-romi" style={{ color: 'var(--romi-text-muted)' }}>
              Help -&gt; About
            </span>
          </div>

          {/* Plain About Body (ZERO cards, ZERO badges, ZERO placeholder text) */}
          <div className="p-6 space-y-5">
            <div className="flex items-center gap-4">
              {parsed.photo ? (
                <img
                  src={parsed.photo}
                  alt={DEVELOPER_FIXED.name}
                  className="w-12 h-12 rounded-[2px] object-cover border"
                  style={{ borderColor: 'var(--romi-border)' }}
                />
              ) : (
                <div
                  className="w-12 h-12 rounded-[2px] border flex items-center justify-center text-[15px] font-semibold shrink-0"
                  style={{
                    backgroundColor: 'var(--romi-bg-subtle)',
                    borderColor: 'var(--romi-border)',
                    color: 'var(--romi-text-primary)',
                  }}
                  aria-label="Developer initials monogram"
                >
                  {initials}
                </div>
              )}

              <div>
                <div className="flex items-center gap-2">
                  <RomiHeartMark size={24} variant={heartVariant} detail="small" />
                  <h3 className="text-[16px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                    {DEVELOPER_FIXED.name}
                  </h3>
                </div>
                <div className="text-[12.5px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
                  {DEVELOPER_FIXED.headline}
                </div>
              </div>
            </div>

            <div className="border-t pt-4 space-y-3 text-[13px] leading-relaxed" style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}>
              <p>{DEVELOPER_FIXED.bio}</p>
              {parsed.extra_bio && <p>{parsed.extra_bio}</p>}
            </div>

            {parsed.education.length > 0 && (
              <div className="border-t pt-3 space-y-1" style={{ borderColor: 'var(--romi-border)' }}>
                <div className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>Education</div>
                <ul className="space-y-1 text-[12.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                  {parsed.education.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            )}

            {parsed.experience.length > 0 && (
              <div className="border-t pt-3 space-y-1" style={{ borderColor: 'var(--romi-border)' }}>
                <div className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>Experience</div>
                <ul className="space-y-1 text-[12.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                  {parsed.experience.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            )}

            {parsed.research_interests.length > 0 && (
              <div className="border-t pt-3 space-y-1" style={{ borderColor: 'var(--romi-border)' }}>
                <div className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>Research Interests</div>
                <ul className="space-y-1 text-[12.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                  {parsed.research_interests.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            )}

            {parsed.notable_work.length > 0 && (
              <div className="border-t pt-3 space-y-1" style={{ borderColor: 'var(--romi-border)' }}>
                <div className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>Notable Work</div>
                <ul className="space-y-1 text-[12.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                  {parsed.notable_work.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            )}

            {parsed.certifications.length > 0 && (
              <div className="border-t pt-3 space-y-1" style={{ borderColor: 'var(--romi-border)' }}>
                <div className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>Certifications</div>
                <ul className="space-y-1 text-[12.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
                  {parsed.certifications.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            )}

            {linkEntries.length > 0 && (
              <div className="border-t pt-3 space-y-1" style={{ borderColor: 'var(--romi-border)' }}>
                <div className="text-[12px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>Links</div>
                <ul className="space-y-1 text-[12.5px] font-mono-romi" style={{ color: 'var(--romi-text-secondary)' }}>
                  {linkEntries.map((l) => (
                    <li key={l.label}>
                      {l.label}: {l.value}
                    </li>
                  ))}
                </ul>
              </div>
            )}

            <div
              className="border-t pt-3 flex items-center justify-between text-[11.5px]"
              style={{ borderColor: 'var(--romi-border)', color: 'var(--romi-text-muted)' }}
            >
              <span>© 2026 Syed Hamza Ali Shah</span>
              <button
                type="button"
                disabled
                className="px-3 py-1 border rounded-[3px] text-[12px]"
                style={{
                  backgroundColor: 'var(--romi-bg-subtle)',
                  borderColor: 'var(--romi-control-border)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                Close
              </button>
            </div>
          </div>
        </section>

        {/* Live about.toml parser tester */}
        <section
          className="xl:col-span-6 border rounded-[3px]"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div
            className="px-3 py-2 border-b flex items-center justify-between gap-2"
            style={{ borderColor: 'var(--romi-border)' }}
          >
            <span className="text-[12.5px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
              about.toml Live Tester (Root file left empty per owner instruction)
            </span>
            <button
              type="button"
              onClick={() => setTomlText(EMPTY_ABOUT_TOML)}
              className="px-2 py-0.5 text-[11.5px] border rounded-[3px] cursor-pointer"
              style={{
                backgroundColor: 'var(--romi-bg-surface)',
                borderColor: 'var(--romi-control-border)',
                color: 'var(--romi-text-primary)',
              }}
            >
              Reset to empty
            </button>
          </div>

          <div className="p-3 space-y-3">
            <label htmlFor="about-toml-editor" className="block text-[11.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
              Edit optional fields below to verify that empty fields stay hidden and populated fields render cleanly:
            </label>
            <textarea
              id="about-toml-editor"
              rows={13}
              value={tomlText}
              onChange={(e) => setTomlText(e.target.value)}
              spellCheck={false}
              className="w-full p-2.5 border rounded-[3px] font-mono-romi text-[12px] leading-relaxed"
              style={{
                backgroundColor: 'var(--romi-bg-canvas)',
                borderColor: 'var(--romi-control-border)',
                color: 'var(--romi-text-primary)',
              }}
            />

            <div className="text-[12px] flex items-center justify-between pt-1" style={{ color: 'var(--romi-text-secondary)' }}>
              <span>Visible optional sections:</span>
              <span className="font-mono-romi" style={{ color: 'var(--romi-text-primary)' }}>
                {visibleSections.length === 0 ? 'None (all empty fields hidden)' : visibleSections.join(', ')}
              </span>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
