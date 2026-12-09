import fs from 'node:fs';
import path from 'node:path';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { WireframeSvg } from '../src/components/WireframeSvg';
import { generateRomiHeartSvgSource } from '../src/components/RomiHeartMark';
import type { HeartVariant } from '../src/generated/tokens';

const repoRoot = path.resolve(import.meta.dirname, '../../..');
const wireframesDir = path.join(repoRoot, 'docs/design/wireframes');
const brandDir = path.join(repoRoot, 'docs/design/brand');

fs.mkdirSync(wireframesDir, { recursive: true });
fs.mkdirSync(brandDir, { recursive: true });

const EXPORTS: Array<{ id: string; filename: string }> = [
  { id: 'main-window', filename: '01-main-window.svg' },
  { id: 'console', filename: '02-vm-console.svg' },
  { id: 'vm-settings', filename: '03-vm-settings.svg' },
  { id: 'network-editor', filename: '04-virtual-network-editor.svg' },
  { id: 'snapshot-manager', filename: '05-snapshot-manager.svg' },
  { id: 'new-vm-wizard', filename: '06-new-vm-wizard.svg' },
  { id: 'preferences', filename: '07-preferences.svg' },
  { id: 'about', filename: '08-about-developer.svg' },
];

for (const item of EXPORTS) {
  const rawSvg = renderToStaticMarkup(
    React.createElement(WireframeSvg, {
      id: item.id,
      theme: 'light',
      showAnnotations: true,
      showGrid: false,
      standalone: true,
    })
  );
  const standaloneSvg = `<?xml version="1.0" encoding="UTF-8"?>\n${rawSvg}\n`;
  fs.writeFileSync(path.join(wireframesDir, item.filename), standaloneSvg, 'utf8');
}

const HEART_VARIANTS: HeartVariant[] = ['color-light', 'color-dark', 'mono-light', 'mono-dark'];
for (const variant of HEART_VARIANTS) {
  const detailedSvg = `<?xml version="1.0" encoding="UTF-8"?>\n${generateRomiHeartSvgSource(512, variant, 'detailed')}\n`;
  fs.writeFileSync(path.join(brandDir, `romi-heart-${variant}.svg`), detailedSvg, 'utf8');

  const smallSvg = `<?xml version="1.0" encoding="UTF-8"?>\n${generateRomiHeartSvgSource(24, variant, 'small')}\n`;
  fs.writeFileSync(path.join(brandDir, `romi-heart-small-${variant}.svg`), smallSvg, 'utf8');
}

console.log(
  `Exported ${EXPORTS.length} standalone SVG wireframes to docs/design/wireframes/ and ${HEART_VARIANTS.length * 2} brand marks (detailed + small) to docs/design/brand/`
);
