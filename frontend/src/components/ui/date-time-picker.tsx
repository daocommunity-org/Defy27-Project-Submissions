"use client";

import { useMemo, useState } from "react";
import { CalendarIcon, ChevronLeft, ChevronRight, Clock } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { cn } from "@/lib/utils";

const WEEKDAYS = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

function pad2(n: number): string {
  return String(n).padStart(2, "0");
}

function parseLocalDateTime(value: string): {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
} | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})$/.exec(value.trim());
  if (!m) return null;
  const year = Number(m[1]);
  const month = Number(m[2]) - 1;
  const day = Number(m[3]);
  const hour = Number(m[4]);
  const minute = Number(m[5]);
  if (month < 0 || month > 11 || day < 1 || day > 31 || hour > 23 || minute > 59) {
    return null;
  }
  const check = new Date(year, month, day);
  if (
    check.getFullYear() !== year ||
    check.getMonth() !== month ||
    check.getDate() !== day
  ) {
    return null;
  }
  return { year, month, day, hour, minute };
}

function formatDisplay(value: string): string {
  const parsed = parseLocalDateTime(value);
  if (!parsed) return "Select date & time";
  const d = new Date(
    parsed.year,
    parsed.month,
    parsed.day,
    parsed.hour,
    parsed.minute,
  );
  return d.toLocaleString(undefined, {
    month: "short",
    day: "numeric",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function buildValue(
  year: number,
  month: number,
  day: number,
  hour: number,
  minute: number,
): string {
  return `${year}-${pad2(month + 1)}-${pad2(day)}T${pad2(hour)}:${pad2(minute)}`;
}

export function DateTimePicker({
  id,
  value,
  onChange,
  ariaInvalid = false,
  required = false,
  disabled = false,
  className,
}: {
  id?: string;
  value: string;
  onChange: (next: string) => void;
  ariaInvalid?: boolean;
  required?: boolean;
  disabled?: boolean;
  className?: string;
}) {
  const [open, setOpen] = useState(false);
  const parsed = parseLocalDateTime(value);
  const fallbackNow = useMemo(() => new Date(), []);

  const [viewYear, setViewYear] = useState(
    parsed?.year ?? fallbackNow.getFullYear(),
  );
  const [viewMonth, setViewMonth] = useState(
    parsed?.month ?? fallbackNow.getMonth(),
  );

  const todayYear = fallbackNow.getFullYear();
  const todayMonth = fallbackNow.getMonth();
  const todayDay = fallbackNow.getDate();

  const days = useMemo(() => {
    const firstWeekday = new Date(viewYear, viewMonth, 1).getDay();
    const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    const cells: Array<number | null> = [];
    for (let i = 0; i < firstWeekday; i++) cells.push(null);
    for (let d = 1; d <= daysInMonth; d++) cells.push(d);
    return cells;
  }, [viewYear, viewMonth]);

  const handleOpenChange = (next: boolean) => {
    if (next) {
      const current = parseLocalDateTime(value);
      setViewYear(current?.year ?? fallbackNow.getFullYear());
      setViewMonth(current?.month ?? fallbackNow.getMonth());
    }
    setOpen(next);
  };

  const prevMonth = () => {
    if (viewMonth === 0) {
      setViewMonth(11);
      setViewYear((y) => y - 1);
    } else {
      setViewMonth((m) => m - 1);
    }
  };

  const nextMonth = () => {
    if (viewMonth === 11) {
      setViewMonth(0);
      setViewYear((y) => y + 1);
    } else {
      setViewMonth((m) => m + 1);
    }
  };

  const selectDay = (day: number) => {
    const hour = parsed?.hour ?? 9;
    const minute = parsed?.minute ?? 0;
    onChange(buildValue(viewYear, viewMonth, day, hour, minute));
  };

  const updateTime = (nextHour: number, nextMinute: number) => {
    const daysInViewMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    const base = parsed ?? {
      year: viewYear,
      month: viewMonth,
      day: Math.min(todayDay, daysInViewMonth),
      hour: 9,
      minute: 0,
    };
    const clampedH = Math.max(
      0,
      Math.min(23, Number.isFinite(nextHour) ? Math.trunc(nextHour) : 0),
    );
    const clampedM = Math.max(
      0,
      Math.min(59, Number.isFinite(nextMinute) ? Math.trunc(nextMinute) : 0),
    );
    onChange(buildValue(base.year, base.month, base.day, clampedH, clampedM));
  };

  return (
    <Popover open={open} onOpenChange={handleOpenChange}>
      <PopoverTrigger
        render={
          <Button
            id={id}
            type="button"
            variant="outline"
            disabled={disabled}
            aria-invalid={ariaInvalid}
            aria-required={required}
            className={cn(
              "h-10 w-full justify-start gap-2.5 px-3 font-mono text-xs font-normal tabular-nums",
              !parsed && "text-muted-foreground",
              ariaInvalid && "border-destructive",
              className,
            )}
          />
        }
      >
        <CalendarIcon
          className="size-4 shrink-0 text-muted-foreground"
          strokeWidth={1.5}
          aria-hidden="true"
        />
        <span className="truncate">{formatDisplay(value)}</span>
      </PopoverTrigger>
      <PopoverContent className="w-[18.5rem] space-y-4">
        <div className="flex items-center justify-between">
          <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            aria-label="Previous month"
            onClick={prevMonth}
          >
            <ChevronLeft className="size-4" strokeWidth={1.5} aria-hidden="true" />
          </Button>
          <span className="text-sm font-medium text-foreground">
            {MONTHS[viewMonth]} {viewYear}
          </span>
          <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            aria-label="Next month"
            onClick={nextMonth}
          >
            <ChevronRight className="size-4" strokeWidth={1.5} aria-hidden="true" />
          </Button>
        </div>

        <div className="grid grid-cols-7 gap-1 text-center">
          {WEEKDAYS.map((wd) => (
            <div
              key={wd}
              className="pb-1 text-[11px] font-medium text-muted-foreground"
            >
              {wd}
            </div>
          ))}
          {days.map((day, idx) => {
            if (day === null) return <div key={`empty-${idx}`} />;
            const isSelected =
              parsed !== null &&
              parsed.year === viewYear &&
              parsed.month === viewMonth &&
              parsed.day === day;
            const isToday =
              todayYear === viewYear &&
              todayMonth === viewMonth &&
              todayDay === day;

            return (
              <button
                key={day}
                type="button"
                onClick={() => selectDay(day)}
                aria-label={`${MONTHS[viewMonth]} ${day}, ${viewYear}`}
                aria-pressed={isSelected}
                className={cn(
                  "flex size-8 items-center justify-center rounded-lg font-mono text-xs tabular-nums transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                  isSelected
                    ? "bg-primary font-medium text-primary-foreground"
                    : "text-foreground/85 hover:bg-muted",
                  !isSelected && isToday && "ring-1 ring-primary/50 text-primary",
                )}
              >
                {day}
              </button>
            );
          })}
        </div>

        <div className="flex items-center justify-between gap-3 border-t border-border pt-3">
          <div className="flex items-center gap-1.5 text-xs text-muted-foreground">
            <Clock className="size-3.5" strokeWidth={1.5} aria-hidden="true" />
            <span>Time</span>
          </div>
          <div className="flex items-center gap-1.5">
            <Input
              type="number"
              min={0}
              max={23}
              step={1}
              aria-label="Hour"
              value={pad2(parsed?.hour ?? 9)}
              onChange={(e) =>
                updateTime(Number(e.target.value), parsed?.minute ?? 0)
              }
              className="h-8 w-14 px-2 text-center font-mono text-xs tabular-nums"
            />
            <span className="font-mono text-xs text-muted-foreground">:</span>
            <Input
              type="number"
              min={0}
              max={59}
              step={1}
              aria-label="Minute"
              value={pad2(parsed?.minute ?? 0)}
              onChange={(e) =>
                updateTime(parsed?.hour ?? 9, Number(e.target.value))
              }
              className="h-8 w-14 px-2 text-center font-mono text-xs tabular-nums"
            />
          </div>
        </div>

        <div className="flex justify-end">
          <Button
            type="button"
            size="sm"
            onClick={() => setOpen(false)}
          >
            Done
          </Button>
        </div>
      </PopoverContent>
    </Popover>
  );
}
