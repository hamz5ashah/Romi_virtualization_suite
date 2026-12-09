import { HEART_PALETTES, type HeartVariant } from '../generated/tokens';

export type { HeartVariant };

export type HeartDetail = 'auto' | 'small' | 'detailed';

export const SMALL_HEART_MAX_PX = 32;

export function getHeartPalette(variant: HeartVariant) {
  return HEART_PALETTES[variant];
}

export function isSmallHeartSize(size: number, detail: HeartDetail = 'auto'): boolean {
  if (detail === 'small') return true;
  if (detail === 'detailed') return false;
  return size <= SMALL_HEART_MAX_PX;
}

/**
 * Shared SVG paths for the Romi anatomical heart mark (64x64 viewBox).
 * - Small tier (16 / 24 / 32 px, UI chrome, tray, About wireframe):
 *   simplified silhouette with thicker shapes/strokes and ZERO inner vessel lines.
 * - Detailed tier (48 / 64 / 512 px):
 *   full anatomical mark with chamber plane, superior branches, and coronary vessels.
 */
export function RomiHeartPaths({
  variant,
  small,
}: {
  variant: HeartVariant;
  small: boolean;
}) {
  const p = getHeartPalette(variant);

  if (small) {
    return (
      <g data-heart-tier="small">
        {/* Bold superior vena cava stub — thick solid silhouette */}
        <path
          d="M20.5 20V9.5C20.5 7.8 21.8 6.5 23.5 6.5H28.5V19"
          fill={p.vesselStroke}
          stroke={p.outline}
          strokeWidth={3.6}
          strokeLinejoin="round"
        />
        {/* Thick overarching aortic arch — no thin hair branches */}
        <path
          d="M31.5 21V13C31.5 8.2 35.2 5 39.8 5C44.4 5 47.5 8.5 47.5 13.4V20.5"
          stroke={p.vesselStroke}
          strokeWidth={6.6}
          strokeLinecap="round"
        />
        {/* Fuller, thicker asymmetric anatomical heart body — zero inner vessel lines */}
        <path
          d="M17.2 23.2C14.2 27.8 14 35.4 17.8 42.6C21.6 49.8 29.2 55.8 36.4 58.6C38.8 59.5 41.6 58.4 43.2 56.1C49 47.8 52.2 39 50.6 30.2C49.5 23.8 45.2 19.6 39.8 18.6C35.8 17.9 32.2 19.8 30 22.2C26.8 18.9 20.8 17.8 17.2 23.2Z"
          fill={p.bodyFill}
          stroke={p.outline}
          strokeWidth={3.6}
          strokeLinejoin="round"
        />
      </g>
    );
  }

  return (
    <g data-heart-tier="detailed">
      <path
        d="M22 18V10.5C22 9.1 23.1 8 24.5 8H28.5V17"
        fill={p.chamberFill}
        stroke={p.outline}
        strokeWidth={2.2}
        strokeLinejoin="round"
      />
      <path
        d="M31 20V13.5C31 9.4 34.4 6.5 38.5 6.5C42.6 6.5 45.5 9.6 45.5 13.8V19"
        stroke={p.vesselStroke}
        strokeWidth={4.4}
        strokeLinecap="round"
      />
      <path
        d="M35 8V5M39 7V4M43 8.5V5.5"
        stroke={p.outline}
        strokeWidth={2}
        strokeLinecap="round"
      />
      <path
        d="M18.5 23.5C15.8 27.6 15.5 34.4 18.8 41.2C22.2 48.1 29.4 54.4 36.2 57.5C38.4 58.5 40.9 57.4 42.3 55.4C47.8 47.6 50.8 39.2 49.4 30.8C48.4 24.7 44.6 20.6 39.6 19.6C35.8 18.9 32.5 20.6 30.4 22.8C27.5 19.8 21.8 18.6 18.5 23.5Z"
        fill={p.bodyFill}
        stroke={p.outline}
        strokeWidth={2.2}
        strokeLinejoin="round"
      />
      <path
        d="M33.5 20.2C36.8 21.5 39.8 24.2 41.2 28.5C36.6 28.8 32.8 27.6 29.8 25.1C30.4 22.8 31.8 21.1 33.5 20.2Z"
        fill={p.chamberFill}
      />
      <path
        d="M29.6 27.4C32.2 33.6 35.1 40.2 37.9 49.8"
        stroke={p.coronary}
        strokeWidth={2}
        strokeLinecap="round"
      />
      <path
        d="M32.4 34.5C28.8 36.2 25.6 38.4 23.2 41.2"
        stroke={p.coronary}
        strokeWidth={1.6}
        strokeLinecap="round"
      />
      <path
        d="M35.2 41.6C38.6 41.2 41.8 42.4 44.2 44.2"
        stroke={p.coronary}
        strokeWidth={1.5}
        strokeLinecap="round"
      />
    </g>
  );
}

/**
 * Generates clean standalone SVG source for the custom Romi anatomical heart mark.
 * Automatically uses the simplified small-size heart (no inner vessel lines, thicker shapes)
 * at <= 32 px (16/24/32 px) and the full detailed mark at > 32 px (48/64/512 px).
 */
export function generateRomiHeartSvgSource(
  size: number,
  variant: HeartVariant,
  detail: HeartDetail = 'auto'
): string {
  const p = getHeartPalette(variant);
  const small = isSmallHeartSize(size, detail);

  if (small) {
    return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 64 64" fill="none" role="img" aria-label="Romi simplified small heart mark" data-heart-tier="small">
  <path d="M20.5 20V9.5C20.5 7.8 21.8 6.5 23.5 6.5H28.5V19" fill="${p.vesselStroke}" stroke="${p.outline}" stroke-width="3.6" stroke-linejoin="round"/>
  <path d="M31.5 21V13C31.5 8.2 35.2 5 39.8 5C44.4 5 47.5 8.5 47.5 13.4V20.5" stroke="${p.vesselStroke}" stroke-width="6.6" stroke-linecap="round"/>
  <path d="M17.2 23.2C14.2 27.8 14 35.4 17.8 42.6C21.6 49.8 29.2 55.8 36.4 58.6C38.8 59.5 41.6 58.4 43.2 56.1C49 47.8 52.2 39 50.6 30.2C49.5 23.8 45.2 19.6 39.8 18.6C35.8 17.9 32.2 19.8 30 22.2C26.8 18.9 20.8 17.8 17.2 23.2Z" fill="${p.bodyFill}" stroke="${p.outline}" stroke-width="3.6" stroke-linejoin="round"/>
</svg>`;
  }

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 64 64" fill="none" role="img" aria-label="Romi anatomical heart mark" data-heart-tier="detailed">
  <path d="M22 18V10.5C22 9.1 23.1 8 24.5 8H28.5V17" fill="${p.chamberFill}" stroke="${p.outline}" stroke-width="2.2" stroke-linejoin="round"/>
  <path d="M31 20V13.5C31 9.4 34.4 6.5 38.5 6.5C42.6 6.5 45.5 9.6 45.5 13.8V19" stroke="${p.vesselStroke}" stroke-width="4.4" stroke-linecap="round"/>
  <path d="M35 8V5M39 7V4M43 8.5V5.5" stroke="${p.outline}" stroke-width="2" stroke-linecap="round"/>
  <path d="M18.5 23.5C15.8 27.6 15.5 34.4 18.8 41.2C22.2 48.1 29.4 54.4 36.2 57.5C38.4 58.5 40.9 57.4 42.3 55.4C47.8 47.6 50.8 39.2 49.4 30.8C48.4 24.7 44.6 20.6 39.6 19.6C35.8 18.9 32.5 20.6 30.4 22.8C27.5 19.8 21.8 18.6 18.5 23.5Z" fill="${p.bodyFill}" stroke="${p.outline}" stroke-width="2.2" stroke-linejoin="round"/>
  <path d="M33.5 20.2C36.8 21.5 39.8 24.2 41.2 28.5C36.6 28.8 32.8 27.6 29.8 25.1C30.4 22.8 31.8 21.1 33.5 20.2Z" fill="${p.chamberFill}"/>
  <path d="M29.6 27.4C32.2 33.6 35.1 40.2 37.9 49.8" stroke="${p.coronary}" stroke-width="2" stroke-linecap="round"/>
  <path d="M32.4 34.5C28.8 36.2 25.6 38.4 23.2 41.2" stroke="${p.coronary}" stroke-width="1.6" stroke-linecap="round"/>
  <path d="M35.2 41.6C38.6 41.2 41.8 42.4 44.2 44.2" stroke="${p.coronary}" stroke-width="1.5" stroke-linecap="round"/>
</svg>`;
}

interface RomiHeartMarkProps {
  size?: number;
  variant?: HeartVariant;
  detail?: HeartDetail;
  className?: string;
}

export function RomiHeartMark({
  size = 20,
  variant = 'color-light',
  detail = 'auto',
  className = '',
}: RomiHeartMarkProps) {
  const small = isSmallHeartSize(size, detail);

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      fill="none"
      role="img"
      aria-label={small ? 'Romi simplified small heart mark' : 'Romi heart mark'}
      data-heart-tier={small ? 'small' : 'detailed'}
      className={`shrink-0 ${className}`}
    >
      <RomiHeartPaths variant={variant} small={small} />
    </svg>
  );
}
