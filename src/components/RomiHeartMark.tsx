export type HeartVariant = 'color-light' | 'color-dark' | 'mono-light' | 'mono-dark';

interface HeartPalette {
  bodyFill: string;
  chamberFill: string;
  vesselStroke: string;
  outline: string;
  coronary: string;
}

export function getHeartPalette(variant: HeartVariant): HeartPalette {
  switch (variant) {
    case 'color-light':
      return {
        bodyFill: '#A31B2E',
        chamberFill: '#7D1221',
        vesselStroke: '#5F1520',
        outline: '#4A0D16',
        coronary: '#F3D1D6',
      };
    case 'color-dark':
      return {
        bodyFill: '#C92A3F',
        chamberFill: '#9B1A2C',
        vesselStroke: '#E86C7B',
        outline: '#F4A0AA',
        coronary: '#FAD9DE',
      };
    case 'mono-light':
      return {
        bodyFill: '#1E1F22',
        chamberFill: '#3B3E45',
        vesselStroke: '#1E1F22',
        outline: '#16171A',
        coronary: '#FFFFFF',
      };
    case 'mono-dark':
      return {
        bodyFill: '#E5E6EA',
        chamberFill: '#B9BDC6',
        vesselStroke: '#E5E6EA',
        outline: '#FFFFFF',
        coronary: '#161719',
      };
  }
}

/**
 * Generates clean standalone SVG source for the custom Romi anatomical heart mark.
 * Designed specifically for 16px-512px legibility without relying on emoji fonts.
 */
export function generateRomiHeartSvgSource(size: number, variant: HeartVariant): string {
  const p = getHeartPalette(variant);
  const compact = size <= 20;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 64 64" fill="none" role="img" aria-label="Romi anatomical heart mark">
  <!-- Superior vena cava & pulmonary vessels -->
  <path d="M22 18V10.5C22 9.1 23.1 8 24.5 8H28.5V17" fill="${p.chamberFill}" stroke="${p.outline}" stroke-width="${compact ? 3 : 2.2}" stroke-linejoin="round"/>
  <!-- Aortic arch with three arterial branches -->
  <path d="M31 20V13.5C31 9.4 34.4 6.5 38.5 6.5C42.6 6.5 45.5 9.6 45.5 13.8V19" stroke="${p.vesselStroke}" stroke-width="${compact ? 5.2 : 4.4}" stroke-linecap="round"/>
  <path d="M35 8V5M39 7V4M43 8.5V5.5" stroke="${p.outline}" stroke-width="${compact ? 2.4 : 2}" stroke-linecap="round"/>
  <!-- Primary ventricular body (custom anatomical silhouette) -->
  <path d="M18.5 23.5C15.8 27.6 15.5 34.4 18.8 41.2C22.2 48.1 29.4 54.4 36.2 57.5C38.4 58.5 40.9 57.4 42.3 55.4C47.8 47.6 50.8 39.2 49.4 30.8C48.4 24.7 44.6 20.6 39.6 19.6C35.8 18.9 32.5 20.6 30.4 22.8C27.5 19.8 21.8 18.6 18.5 23.5Z" fill="${p.bodyFill}" stroke="${p.outline}" stroke-width="${compact ? 2.8 : 2.2}" stroke-linejoin="round"/>
  <!-- Left auricle / pulmonary trunk separation -->
  <path d="M33.5 20.2C36.8 21.5 39.8 24.2 41.2 28.5C36.6 28.8 32.8 27.6 29.8 25.1C30.4 22.8 31.8 21.1 33.5 20.2Z" fill="${p.chamberFill}"/>
  ${
    compact
      ? `<path d="M30 28C32.5 34 35.2 40.5 38 49" stroke="${p.coronary}" stroke-width="2.4" stroke-linecap="round"/>`
      : `<!-- Interventricular coronary sulcus -->
  <path d="M29.6 27.4C32.2 33.6 35.1 40.2 37.9 49.8" stroke="${p.coronary}" stroke-width="2" stroke-linecap="round"/>
  <path d="M32.4 34.5C28.8 36.2 25.6 38.4 23.2 41.2" stroke="${p.coronary}" stroke-width="1.6" stroke-linecap="round"/>
  <path d="M35.2 41.6C38.6 41.2 41.8 42.4 44.2 44.2" stroke="${p.coronary}" stroke-width="1.5" stroke-linecap="round"/>`
  }
</svg>`;
}

interface RomiHeartMarkProps {
  size?: number;
  variant?: HeartVariant;
  className?: string;
}

export function RomiHeartMark({
  size = 20,
  variant = 'color-light',
  className = '',
}: RomiHeartMarkProps) {
  const p = getHeartPalette(variant);
  const compact = size <= 20;

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      fill="none"
      role="img"
      aria-label="Romi heart mark"
      className={`shrink-0 ${className}`}
    >
      <path
        d="M22 18V10.5C22 9.1 23.1 8 24.5 8H28.5V17"
        fill={p.chamberFill}
        stroke={p.outline}
        strokeWidth={compact ? 3 : 2.2}
        strokeLinejoin="round"
      />
      <path
        d="M31 20V13.5C31 9.4 34.4 6.5 38.5 6.5C42.6 6.5 45.5 9.6 45.5 13.8V19"
        stroke={p.vesselStroke}
        strokeWidth={compact ? 5.2 : 4.4}
        strokeLinecap="round"
      />
      <path
        d="M35 8V5M39 7V4M43 8.5V5.5"
        stroke={p.outline}
        strokeWidth={compact ? 2.4 : 2}
        strokeLinecap="round"
      />
      <path
        d="M18.5 23.5C15.8 27.6 15.5 34.4 18.8 41.2C22.2 48.1 29.4 54.4 36.2 57.5C38.4 58.5 40.9 57.4 42.3 55.4C47.8 47.6 50.8 39.2 49.4 30.8C48.4 24.7 44.6 20.6 39.6 19.6C35.8 18.9 32.5 20.6 30.4 22.8C27.5 19.8 21.8 18.6 18.5 23.5Z"
        fill={p.bodyFill}
        stroke={p.outline}
        strokeWidth={compact ? 2.8 : 2.2}
        strokeLinejoin="round"
      />
      <path
        d="M33.5 20.2C36.8 21.5 39.8 24.2 41.2 28.5C36.6 28.8 32.8 27.6 29.8 25.1C30.4 22.8 31.8 21.1 33.5 20.2Z"
        fill={p.chamberFill}
      />
      {compact ? (
        <path
          d="M30 28C32.5 34 35.2 40.5 38 49"
          stroke={p.coronary}
          strokeWidth={2.4}
          strokeLinecap="round"
        />
      ) : (
        <>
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
        </>
      )}
    </svg>
  );
}
