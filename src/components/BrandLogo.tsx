interface BrandLogoProps {
  size?: number;
}

export function BrandLogo({ size = 24 }: BrandLogoProps) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 128 128"
      width={size}
      height={size}
      fill="none"
      aria-hidden="true"
    >
      <rect
        x="4"
        y="4"
        width="120"
        height="120"
        rx="26"
        fill="#141619"
        stroke="#2B3038"
        strokeWidth="3"
      />
      <path
        d="M26 84L64 102L102 84L88 77.5L64 89L40 77.5L26 84Z"
        fill="#2A3039"
        stroke="#3D4652"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
      <path
        d="M26 65L64 83L102 65L88 58.5L64 70L40 58.5L26 65Z"
        fill="#3B434F"
        stroke="#535D6B"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
      <path d="M26 44L64 26L102 44L64 62L26 44Z" fill="#D9822B" />
      <path d="M35 44L64 30.5L93 44L64 57.5L35 44Z" fill="#E59846" fillOpacity="0.35" />
      <path d="M51 44L64 38L77 44L64 50L51 44Z" fill="#141619" fillOpacity="0.82" />
    </svg>
  );
}
