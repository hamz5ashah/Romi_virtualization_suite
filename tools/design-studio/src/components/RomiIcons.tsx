/**
 * Single-family, single-stroke-weight (1.5px) custom SVG icon set drawn on 16/20/24px grids
 * for Romi virtualization concepts and status indicators.
 */

export type RomiIconName =
  | 'power-on'
  | 'power-off'
  | 'suspend'
  | 'reset'
  | 'snapshot'
  | 'revert'
  | 'clone'
  | 'vswitch'
  | 'nat'
  | 'bridged'
  | 'nvme'
  | 'vtpm'
  | 'serial'
  | 'isolation'
  | 'status-done'
  | 'status-written'
  | 'status-progress'
  | 'status-blocked'
  | 'status-planned'
  | 'restart-req'
  | 'search'
  | 'command'
  | 'download'
  | 'close'
  | 'wireframe'
  | 'tokens'
  | 'architecture'
  | 'shield'
  | 'checklist'
  | 'person'
  | 'brand';

interface RomiIconProps {
  name: RomiIconName;
  size?: 16 | 20 | 24;
  className?: string;
}

export function RomiIcon({ name, size = 16, className = '' }: RomiIconProps) {
  const strokeWidth = 1.5;

  const renderPaths = () => {
    switch (name) {
      case 'power-on':
        return <path d="M5.5 3.5L13 8L5.5 12.5V3.5Z" />;
      case 'power-off':
        return <rect x="4" y="4" width="8" height="8" rx="1" />;
      case 'suspend':
        return (
          <>
            <path d="M5.5 3.5V12.5" />
            <path d="M10.5 3.5V12.5" />
          </>
        );
      case 'reset':
        return (
          <>
            <path d="M12.5 8A4.5 4.5 0 1 1 11.2 4.8" />
            <path d="M11.5 2.5V5.2H8.8" />
          </>
        );
      case 'snapshot':
        return (
          <>
            <rect x="2.5" y="4.5" width="11" height="8.5" rx="1" />
            <path d="M5.5 4.5L6.5 2.75H9.5L10.5 4.5" />
            <circle cx="8" cy="8.75" r="2" />
          </>
        );
      case 'revert':
        return (
          <>
            <path d="M4.5 6.5H10A3 3 0 0 1 10 12.5H6.5" />
            <path d="M6.75 4L4.25 6.5L6.75 9" />
          </>
        );
      case 'clone':
        return (
          <>
            <rect x="2.5" y="2.5" width="7.5" height="7.5" rx="1" />
            <path d="M6 10V13.5H13.5V6H10" />
          </>
        );
      case 'vswitch':
        return (
          <>
            <rect x="2" y="5.5" width="12" height="5" rx="1" />
            <path d="M4.5 8H6M7.25 8H8.75M10 8H11.5" />
            <path d="M5 10.5V13.5M11 10.5V13.5M8 2.5V5.5" />
          </>
        );
      case 'nat':
        return (
          <>
            <circle cx="4" cy="8" r="1.75" />
            <circle cx="12" cy="4.5" r="1.75" />
            <circle cx="12" cy="11.5" r="1.75" />
            <path d="M5.75 7.3L10.25 5.2M5.75 8.7L10.25 10.8" />
          </>
        );
      case 'bridged':
        return (
          <>
            <path d="M2 11.5H14" />
            <path d="M3.5 11.5C3.5 7.5 12.5 7.5 12.5 11.5" />
            <path d="M5.5 4.5H10.5M8 4.5V8.5" />
          </>
        );
      case 'nvme':
        return (
          <>
            <rect x="2" y="4.5" width="12" height="7" rx="1" />
            <path d="M4.5 7H7.5V9H4.5V7Z" />
            <path d="M10 7H12M10 9H12" />
          </>
        );
      case 'vtpm':
        return (
          <>
            <rect x="4" y="4" width="8" height="8" rx="1" />
            <path d="M6.5 2V4M9.5 2V4M6.5 12V14M9.5 12V14M2 6.5H4M2 9.5H4M12 6.5H14M12 9.5H14" />
            <rect x="6.5" y="6.5" width="3" height="3" />
          </>
        );
      case 'serial':
        return (
          <>
            <rect x="2" y="3" width="12" height="10" rx="1" />
            <path d="M4.5 6.5L6.75 8.25L4.5 10" />
            <path d="M8.25 10H11.5" />
          </>
        );
      case 'isolation':
        return (
          <>
            <rect x="3.5" y="7" width="9" height="6.5" rx="1" />
            <path d="M5.5 7V5.25A2.5 2.5 0 0 1 10.5 5.25V7" />
          </>
        );
      case 'status-done':
        return (
          <>
            <circle cx="8" cy="8" r="5.75" />
            <path d="M5.5 8.2L7.2 9.9L10.8 6.1" />
          </>
        );
      case 'status-written':
        return (
          <>
            <rect x="3" y="2.25" width="10" height="11.5" rx="1" />
            <path d="M5.5 5.5H10.5M5.5 8H10.5M5.5 10.5H8.5" />
          </>
        );
      case 'status-progress':
        return (
          <>
            <circle cx="8" cy="8" r="5.75" />
            <path d="M8 4.75V8L10.5 9.5" />
          </>
        );
      case 'status-blocked':
        return (
          <>
            <circle cx="8" cy="8" r="5.75" />
            <path d="M5.8 5.8L10.2 10.2M10.2 5.8L5.8 10.2" />
          </>
        );
      case 'status-planned':
        return (
          <>
            <circle cx="8" cy="8" r="5.75" strokeDasharray="2.5 2" />
            <path d="M5.5 8H10.5" />
          </>
        );
      case 'restart-req':
        return (
          <>
            <path d="M8 2.5L14 13H2L8 2.5Z" />
            <path d="M8 6.25V9.25M8 11.25V11.35" />
          </>
        );
      case 'search':
        return (
          <>
            <circle cx="7" cy="7" r="4.5" />
            <path d="M10.4 10.4L13.5 13.5" />
          </>
        );
      case 'command':
        return (
          <>
            <rect x="2" y="3" width="12" height="10" rx="1.5" />
            <path d="M5 7L7 8.5L5 10" />
            <path d="M8.5 10H11" />
          </>
        );
      case 'download':
        return (
          <>
            <path d="M8 2.5V10.5" />
            <path d="M5 7.75L8 10.75L11 7.75" />
            <path d="M3 13H13" />
          </>
        );
      case 'close':
        return <path d="M4 4L12 12M12 4L4 12" />;
      case 'wireframe':
        return (
          <>
            <rect x="2" y="2.5" width="12" height="11" rx="1" />
            <path d="M2 5.5H14M6 5.5V13.5" />
          </>
        );
      case 'tokens':
        return (
          <>
            <rect x="2.5" y="2.5" width="4.5" height="4.5" rx="0.75" />
            <rect x="9" y="2.5" width="4.5" height="4.5" rx="0.75" />
            <rect x="2.5" y="9" width="4.5" height="4.5" rx="0.75" />
            <rect x="9" y="9" width="4.5" height="4.5" rx="0.75" />
          </>
        );
      case 'architecture':
        return (
          <>
            <rect x="5.5" y="2" width="5" height="3.2" rx="0.75" />
            <rect x="2" y="10.8" width="4.5" height="3.2" rx="0.75" />
            <rect x="9.5" y="10.8" width="4.5" height="3.2" rx="0.75" />
            <path d="M8 5.2V8M4.25 10.8V8H11.75V10.8" />
          </>
        );
      case 'shield':
        return (
          <>
            <path d="M8 2L13 4V8C13 11 10.8 13.1 8 14C5.2 13.1 3 11 3 8V4L8 2Z" />
            <path d="M6 8L7.4 9.4L10.3 6.5" />
          </>
        );
      case 'checklist':
        return <path d="M3 4.5H13M3 8H13M3 11.5H10" />;
      case 'person':
        return (
          <>
            <circle cx="8" cy="5.25" r="2.5" />
            <path d="M3 13.5C3.5 10.7 5.5 9.5 8 9.5C10.5 9.5 12.5 10.7 13 13.5" />
          </>
        );
      case 'brand':
        return (
          <>
            <path d="M3 13L8 3L13 13H3Z" />
            <path d="M5.75 9.5H10.25" />
          </>
        );
    }
  };

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className={`shrink-0 ${className}`}
    >
      {renderPaths()}
    </svg>
  );
}

export const VM_CONCEPT_ICONS: Array<{ name: RomiIconName; label: string; usage: string }> = [
  { name: 'power-on', label: 'Power on', usage: 'Start guest vCPUs' },
  { name: 'power-off', label: 'Power off', usage: 'Hard power off' },
  { name: 'suspend', label: 'Suspend', usage: 'Save RAM + device state' },
  { name: 'reset', label: 'Reset', usage: 'Warm platform reset' },
  { name: 'snapshot', label: 'Take snapshot', usage: 'Constant-time CoW capture' },
  { name: 'revert', label: 'Revert state', usage: 'Restore target snapshot' },
  { name: 'clone', label: 'Clone VM', usage: 'Linked or instant clone' },
  { name: 'vswitch', label: 'Virtual switch', usage: 'User-mode L2 switch' },
  { name: 'nat', label: 'NAT network', usage: 'Unprivileged TCP/UDP/ICMP NAT' },
  { name: 'bridged', label: 'Bridged', usage: 'TAP / NDIS physical uplink' },
  { name: 'nvme', label: 'NVMe disk', usage: 'Sparse .rvd storage device' },
  { name: 'vtpm', label: 'vTPM 2.0', usage: 'Isolated per-VM TPM state' },
  { name: 'serial', label: 'Serial console', usage: '16550 UART / M0 guest log' },
  { name: 'isolation', label: 'Strict isolation', usage: 'No clipboard, network, or agent' },
];
