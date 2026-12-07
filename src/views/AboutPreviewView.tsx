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

const SAMPLE_TEST_TOML = `# Optional test input only — clears cleanly when reset to default empty about.toml
photo = ""
extra_bio = "Additional developer bio line loaded from about.toml."
education = []
experience = []
research_interests = ["Hypervisor isolation", "Firmware security"]
notable_work = []
certifications = []

[links]
github = "https://github.com/example-handle"
linkedin = ""
website = ""
email = ""`;

export function AboutPreviewView({ theme }: AboutPreviewViewProps) {
  const [tomlText, setTomlText] = useState(EMPTY_ABOUT_TOML);
  const parsed = parseAboutToml(tomlText);
  const visibleSections = getVisibleOptionalSections(parsed);
  const initials = getInitialsMonogram(DEVELOPER_FIXED.name);
  const year = new Date().getFullYear();

  const heartVariant = theme === 'light' ? 'color-light' : 'color-dark';

  const hasLinks = Object.values(parsed.links).some((v) => v.trim().length > 0);

  return (
    <div className="h-full overflow-y-auto p-4 space-y-5" style={{ backgroundColor: 'var(--romi-bg-canvas)' }}>
      {/* Header */}
      <div className="pb-3 border-b" style={{ borderColor: 'var(--romi-border)' }}>
        <h1 className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
          About the Developer — Exact Section 4 Verification
        </h1>
        <p className="text-[12px] mt-0.5" style={{ color: 'var(--romi-text-secondary)' }}>
          Strictly about Syed Hamza Ali Shah (never describes the software or its version). Empty <code className="font-mono-romi">about.toml</code> fields are omitted completely with zero placeholder text, zero cards, and zero badges.
        </p>
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-12 gap-4 items-start">
        {/* Exact About Window Preview */}
        <section
          aria-label="About the Developer window preview"
          className="xl:col-span-6 border rounded-[3px] overflow-hidden"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border-strong)' }}
        >
          <div
            className="px-3 py-1.5 border-b text-[12px] font-semibold"
            style={{ backgroundColor: 'var(--romi-bg-subtle)', borderColor: 'var(--romi-border)', color: 'var(--romi-text-primary)' }}
          >
            About
          </div>

          {/* Plain layout: no cards, no badges */}
          <div className="p-8 max-w-[460px] mx-auto text-center space-y-4">
            <div className="flex justify-center">
              <RomiHeartMark size={24} variant={heartVariant} />
            </div>

            <div className="flex justify-center">
              {parsed.photo ? (
                <img
                  src={parsed.photo}
                  alt={DEVELOPER_FIXED.name}
                  referrerPolicy="no-referrer"
                  className="w-14 h-14 object-cover border rounded-[3px]"
                  style={{ borderColor: 'var(--romi-border-strong)' }}
                />
              ) : (
                <div
                  aria-label="Developer initials monogram"
                  className="w-14 h-14 flex items-center justify-center border rounded-[3px] text-[16px] font-mono-romi font-semibold"
                  style={{
                    backgroundColor: 'var(--romi-bg-subtle)',
                    borderColor: 'var(--romi-border-strong)',
                    color: 'var(--romi-text-primary)',
                  }}
                >
                  {initials}
                </div>
              )}
            </div>

            <div className="space-y-1">
              <div className="text-[14px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                {DEVELOPER_FIXED.name}
              </div>
              <div className="text-[12px]" style={{ color: 'var(--romi-text-secondary)' }}>
                {DEVELOPER_FIXED.headline}
              </div>
            </div>

            <hr className="border-0 border-t" style={{ borderColor: 'var(--romi-border)' }} />

            <p className="text-[12.5px] leading-relaxed m-0 text-left" style={{ color: 'var(--romi-text-primary)' }}>
              {DEVELOPER_FIXED.bio}
            </p>

            {/* Optional fields from about.toml — rendered ONLY when non-empty */}
            {parsed.extra_bio && (
              <p className="text-[12.5px] leading-relaxed m-0 text-left" style={{ color: 'var(--romi-text-secondary)' }}>
                {parsed.extra_bio}
              </p>
            )}

            {parsed.education.length > 0 && (
              <div className="text-left space-y-1">
                <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>Education</div>
                <ul className="m-0 pl-4 text-[12px] space-y-0.5" style={{ color: 'var(--romi-text-primary)' }}>
                  {parsed.education.map((item) => <li key={item}>{item}</li>)}
                </ul>
              </div>
            )}

            {parsed.experience.length > 0 && (
              <div className="text-left space-y-1">
                <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>Experience</div>
                <ul className="m-0 pl-4 text-[12px] space-y-0.5" style={{ color: 'var(--romi-text-primary)' }}>
                  {parsed.experience.map((item) => <li key={item}>{item}</li>)}
                </ul>
              </div>
            )}

            {parsed.research_interests.length > 0 && (
              <div className="text-left space-y-1">
                <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>Research interests</div>
                <div className="text-[12px]" style={{ color: 'var(--romi-text-primary)' }}>
                  {parsed.research_interests.join(' · ')}
                </div>
              </div>
            )}

            {parsed.notable_work.length > 0 && (
              <div className="text-left space-y-1">
                <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>Notable work</div>
                <ul className="m-0 pl-4 text-[12px] space-y-0.5" style={{ color: 'var(--romi-text-primary)' }}>
                  {parsed.notable_work.map((item) => <li key={item}>{item}</li>)}
                </ul>
              </div>
            )}

            {parsed.certifications.length > 0 && (
              <div className="text-left space-y-1">
                <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>Certifications</div>
                <ul className="m-0 pl-4 text-[12px] space-y-0.5" style={{ color: 'var(--romi-text-primary)' }}>
                  {parsed.certifications.map((item) => <li key={item}>{item}</li>)}
                </ul>
              </div>
            )}

            {hasLinks && (
              <div className="text-left space-y-1">
                <div className="text-[11px] font-semibold" style={{ color: 'var(--romi-text-secondary)' }}>Links</div>
                <div className="text-[12px] font-mono-romi space-y-0.5" style={{ color: 'var(--romi-text-primary)' }}>
                  {parsed.links.github && <div>GitHub: {parsed.links.github}</div>}
                  {parsed.links.linkedin && <div>LinkedIn: {parsed.links.linkedin}</div>}
                  {parsed.links.website && <div>Website: {parsed.links.website}</div>}
                  {parsed.links.email && <div>Email: {parsed.links.email}</div>}
                </div>
              </div>
            )}

            <hr className="border-0 border-t" style={{ borderColor: 'var(--romi-border)' }} />

            <div className="text-[11.5px]" style={{ color: 'var(--romi-text-secondary)' }}>
              © {year} {DEVELOPER_FIXED.name}.
            </div>
          </div>
        </section>

        {/* Live about.toml tester */}
        <section
          className="xl:col-span-6 border rounded-[3px] p-4 space-y-3"
          style={{ backgroundColor: 'var(--romi-bg-surface)', borderColor: 'var(--romi-border)' }}
        >
          <div className="flex flex-wrap items-center justify-between gap-2 pb-2 border-b" style={{ borderColor: 'var(--romi-border)' }}>
            <div>
              <h2 className="text-[13px] font-semibold" style={{ color: 'var(--romi-text-primary)' }}>
                Live <code className="font-mono-romi">about.toml</code> Parser Tester
              </h2>
              <div className="text-[11px]" style={{ color: 'var(--romi-text-muted)' }}>
                Visible optional sections: {visibleSections.length === 0 ? 'None (all empty fields hidden)' : visibleSections.join(', ')}
              </div>
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => setTomlText(EMPTY_ABOUT_TOML)}
                className="px-2.5 text-[12px] border rounded-[3px] whitespace-nowrap cursor-pointer"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: 'var(--romi-bg-subtle)',
                  borderColor: 'var(--romi-border-strong)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                Reset empty (default)
              </button>
              <button
                type="button"
                onClick={() => setTomlText(SAMPLE_TEST_TOML)}
                className="px-2.5 text-[12px] border rounded-[3px] whitespace-nowrap cursor-pointer"
                style={{
                  height: 'var(--romi-control-h)',
                  backgroundColor: 'var(--romi-bg-subtle)',
                  borderColor: 'var(--romi-border-strong)',
                  color: 'var(--romi-text-primary)',
                }}
              >
                Load sample optional fields
              </button>
            </div>
          </div>

          <label htmlFor="about-toml-editor" className="sr-only">
            about.toml content
          </label>
          <textarea
            id="about-toml-editor"
            rows={15}
            value={tomlText}
            onChange={(e) => setTomlText(e.target.value)}
            spellCheck={false}
            className="w-full p-3 text-[12px] font-mono-romi border rounded-[3px] leading-relaxed"
            style={{
              backgroundColor: 'var(--romi-bg-canvas)',
              borderColor: 'var(--romi-border-strong)',
              color: 'var(--romi-text-primary)',
            }}
          />

          <p className="text-[11px] m-0" style={{ color: 'var(--romi-text-muted)' }}>
            Section 4 compliance check: Version numbers and third-party open-source notices are intentionally absent here and live in Help ▸ Version and Licenses.
          </p>
        </section>
      </div>
    </div>
  );
}
