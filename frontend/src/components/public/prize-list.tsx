import type { TrackPrizeDto } from "@/types/api/tracks";
import styles from "./directory.module.css";

export function PrizeList({
  prizes,
  compact = false,
}: {
  prizes: TrackPrizeDto[];
  compact?: boolean;
}) {
  if (!prizes.length) return null;
  const visible = compact ? prizes.slice(0, 3) : prizes;
  return (
    <dl className={compact ? styles.preview : styles.awards}>
      {visible.map((prize) => (
        <div key={prize.id} className={styles.tier}>
          <dt>{prize.prizeName}</dt>
          <dd>{prize.prize}</dd>
          {!compact && prize.description?.trim() && (
            <dd className={styles.note}>{prize.description}</dd>
          )}
        </div>
      ))}
      {visible.length < prizes.length && (
        <div className="flex justify-end gap-1.5 pt-1 text-xs text-muted-foreground">
          <dt>Additional prizes</dt>
          <dd>{prizes.length - visible.length}</dd>
        </div>
      )}
    </dl>
  );
}
