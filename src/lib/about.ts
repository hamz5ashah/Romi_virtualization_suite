/**
 * Exact Section 4 About the Developer specification and about.toml parser.
 * Rules:
 * - Never invent credentials, employers, awards, or achievements.
 * - Any empty field in about.toml MUST be hidden completely (zero placeholder text).
 */

export const DEVELOPER_FIXED = {
  name: 'Syed Hamza Ali Shah',
  headline: 'Software Engineer · Cybersecurity Researcher · and more',
  bio: 'Syed Hamza Ali Shah is a software engineer and cybersecurity researcher, working across software development, security research, and more.',
} as const;

export interface AboutLinks {
  github: string;
  linkedin: string;
  website: string;
  email: string;
}

export interface AboutOptionalData {
  photo: string;
  extra_bio: string;
  education: string[];
  experience: string[];
  research_interests: string[];
  notable_work: string[];
  certifications: string[];
  links: AboutLinks;
}

export const EMPTY_ABOUT_TOML = `photo = ""
extra_bio = ""
education = []
experience = []
research_interests = []
notable_work = []
certifications = []

[links]
github = ""
linkedin = ""
website = ""
email = ""`;

export function createEmptyAboutData(): AboutOptionalData {
  return {
    photo: '',
    extra_bio: '',
    education: [],
    experience: [],
    research_interests: [],
    notable_work: [],
    certifications: [],
    links: {
      github: '',
      linkedin: '',
      website: '',
      email: '',
    },
  };
}

export function getInitialsMonogram(fullName: string): string {
  const parts = fullName
    .trim()
    .split(/\s+/)
    .filter(Boolean);
  if (parts.length === 0) return '';
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase();
}

function unquote(value: string): string {
  const trimmed = value.trim();
  if (
    (trimmed.startsWith('"') && trimmed.endsWith('"')) ||
    (trimmed.startsWith("'") && trimmed.endsWith("'"))
  ) {
    return trimmed.slice(1, -1).replace(/\\"/g, '"').trim();
  }
  return trimmed;
}

function parseStringArray(raw: string): string[] {
  const trimmed = raw.trim();
  if (!trimmed.startsWith('[') || !trimmed.endsWith(']')) return [];
  const inner = trimmed.slice(1, -1).trim();
  if (!inner) return [];
  const items: string[] = [];
  let current = '';
  let inQuotes = false;
  let quoteChar = '';

  for (let i = 0; i < inner.length; i++) {
    const ch = inner[i];
    if (inQuotes) {
      if (ch === '\\' && i + 1 < inner.length) {
        current += inner[i + 1];
        i++;
      } else if (ch === quoteChar) {
        inQuotes = false;
      } else {
        current += ch;
      }
    } else if (ch === '"' || ch === "'") {
      inQuotes = true;
      quoteChar = ch;
    } else if (ch === ',') {
      const cleaned = current.trim();
      if (cleaned) items.push(cleaned);
      current = '';
    } else {
      current += ch;
    }
  }
  const last = current.trim();
  if (last) items.push(last);
  return items.filter((item) => item.length > 0);
}

/**
 * Minimal deterministic parser for about.toml optional fields.
 * Strips empty strings and empty arrays so no placeholder is ever rendered.
 */
export function parseAboutToml(source: string): AboutOptionalData {
  const data = createEmptyAboutData();
  let section = 'root';

  for (const rawLine of source.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith('#')) continue;

    if (line.startsWith('[') && line.endsWith(']')) {
      section = line.slice(1, -1).trim().toLowerCase();
      continue;
    }

    const eqIdx = line.indexOf('=');
    if (eqIdx === -1) continue;

    const key = line.slice(0, eqIdx).trim().toLowerCase();
    const rawVal = line.slice(eqIdx + 1).trim();

    if (section === 'links') {
      if (key === 'github' || key === 'linkedin' || key === 'website' || key === 'email') {
        data.links[key] = unquote(rawVal);
      }
      continue;
    }

    if (key === 'photo') {
      data.photo = unquote(rawVal);
    } else if (key === 'extra_bio') {
      data.extra_bio = unquote(rawVal);
    } else if (
      key === 'education' ||
      key === 'experience' ||
      key === 'research_interests' ||
      key === 'notable_work' ||
      key === 'certifications'
    ) {
      data[key] = parseStringArray(rawVal);
    }
  }

  return data;
}

export function getVisibleOptionalSections(data: AboutOptionalData): string[] {
  const visible: string[] = [];
  if (data.extra_bio.trim()) visible.push('extra_bio');
  if (data.education.length > 0) visible.push('education');
  if (data.experience.length > 0) visible.push('experience');
  if (data.research_interests.length > 0) visible.push('research_interests');
  if (data.notable_work.length > 0) visible.push('notable_work');
  if (data.certifications.length > 0) visible.push('certifications');
  const hasAnyLink = Object.values(data.links).some((v) => v.trim().length > 0);
  if (hasAnyLink) visible.push('links');
  return visible;
}
