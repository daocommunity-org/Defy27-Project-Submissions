import { useEffect, useRef } from "react";
import { createPortal } from "react-dom";

const streamDurationMs = 4500;
const pieceCount = 180;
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
    const animations = Array.from(layer.current.children, (piece, index) => {
      const drift = Math.random() * 24 - 12;
      const turns = Math.random() * 3 + 2;
      const delay = (index / (pieceCount - 1)) * streamDurationMs;
      return piece.animate(
        [
          { transform: "translateY(0) rotate(0turn)" },
          {
            transform: `translate(${drift}vw, 110vh) rotate(${turns}turn) rotateX(3turn)`,
          },
        ],
        {
          delay,
          duration: 1800 + Math.random() * 800,
          easing: "cubic-bezier(0.33, 0.22, 0.67, 0.62)",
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
      {/* Space consecutive pieces across the viewport using the golden ratio. */}
      {Array.from({ length: pieceCount }, (_, i) => (
        <i
          key={i}
          className={`absolute -top-4 h-3 w-1.5 ${colors[i % colors.length]}`}
          style={{ left: `${(i * 61.8034) % 100}%` }}
        />
      ))}
    </div>,
    document.body,
  );
}
