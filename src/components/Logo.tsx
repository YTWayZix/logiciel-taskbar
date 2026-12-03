/** Marque Tiroir : un tiroir entrouvert d'où dépassent trois applications. */
export function Logo({ className, size = 24 }: { className?: string; size?: number }) {
  return (
    <svg className={className} width={size} height={size} viewBox="0 0 64 64" aria-hidden>
      <defs>
        <linearGradient id="tiroir-bg" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#3D8BFF" />
          <stop offset="1" stopColor="#0A5BD3" />
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="60" height="60" rx="15" fill="url(#tiroir-bg)" />
      <rect x="13" y="11" width="11" height="20" rx="3" fill="#FFFFFF" opacity="0.92" />
      <rect x="26.5" y="15" width="11" height="16" rx="3" fill="#FFD25E" />
      <rect x="40" y="12" width="11" height="19" rx="3" fill="#7EE6C6" />
      <rect x="8" y="29" width="48" height="26" rx="7" fill="#FFFFFF" />
      <rect x="24" y="39" width="16" height="5" rx="2.5" fill="#0A5BD3" />
    </svg>
  );
}
