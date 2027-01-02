import { useEffect, useRef } from "react";
import { createPortal } from "react-dom";

const durationMs = 3500;
const colors = [
  "bg-primary",
  "bg-info",
  "bg-warning",
  "bg-error",
  "bg-success",
];

export function SubmissionConfetti() {
  const layer = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (
      !layer.current ||
      window.matchMedia("(prefers-reduced-motion: reduce)").matches
    )
      return;
    const animations = Array.from(layer.current.children, (piece) => {
      const drift = Math.random() * 24 - 12;
      const turns = Math.random() * 3 + 2;
      const delay = Math.random() * 500;
      return piece.animate(
        [
          { transform: "translateY(-3vh) rotate(0turn)" },
          {
            transform: `translate(${drift}vw, 104vh) rotate(${turns}turn) rotateX(3turn)`,
          },
        ],
        {
          delay,
          duration: durationMs - delay,
          easing: "ease-in",
        },
      );
    });
    return () => animations.forEach((animation) => animation.cancel());
  }, []);

  return createPortal(
    <div
      ref={layer}
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-[60] overflow-hidden motion-reduce:hidden"
    >
      {Array.from({ length: 96 }, (_, i) => (
        <i
          key={i}
          className={`absolute -top-4 h-3 w-1.5 ${colors[i % colors.length]}`}
          style={{ left: `${(i * 100) / 96}%` }}
        />
      ))}
    </div>,
    document.body,
  );
}
