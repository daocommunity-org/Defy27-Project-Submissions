import { getInitials } from "@/lib/url";

/** A stable contour print for projects that have no uploaded cover. */
export function ProjectCoverFallback({
  name,
  track,
}: {
  name: string;
  track?: string;
}) {
  const seed = Array.from(name).reduce(
    (value, letter) => (value * 31 + letter.charCodeAt(0)) % 997,
    0,
  );
  const palette = [
    "var(--secondary)",
    "var(--accent)",
    "var(--card)",
    "color-mix(in srgb, var(--primary) 18%, var(--background))",
  ];
  return (
    <div
      className="relative isolate flex aspect-video flex-col justify-end overflow-hidden rounded-[1.25rem] border border-foreground/15 p-6 text-primary/30"
      style={{ backgroundColor: palette[seed % palette.length] }}
    >
      <svg
        viewBox="0 0 400 225"
        aria-hidden="true"
        className="absolute inset-0 -z-10 h-full w-full"
        preserveAspectRatio="xMidYMid slice"
      >
        <g
          transform={`translate(${280 + (seed % 76)} ${seed % 130}) rotate(${seed % 180})`}
          fill="none"
          stroke="currentColor"
        >
          {Array.from({ length: 36 }, (_, i) => (
            <path
              key={i}
              strokeWidth={1.2}
              vectorEffect="non-scaling-stroke"
              transform={`rotate(${i * ((seed % 5) - 2) * 0.9}) scale(${0.15 + i * 0.09})`}
              d="M0 -84C52 -84 67 -42 63 -12S110 77 53 84S-13 59 -55 51S-93 12 -72 -24S-66 -89 0 -84Z"
            />
          ))}
        </g>
      </svg>
      <span
        className="w-fit rounded-lg bg-background px-3 py-1.5 text-3xl font-bold tracking-tight text-foreground"
        aria-hidden="true"
      >
        {getInitials(name)}
      </span>
      {track && (
        <span className="mt-2 max-w-full w-fit truncate rounded-md bg-background px-2 py-1 text-xs text-foreground">
          {track}
        </span>
      )}
    </div>
  );
}
