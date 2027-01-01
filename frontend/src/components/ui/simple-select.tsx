"use client";

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { cn } from "@/lib/utils";

export interface SelectOption {
  value: string;
  label: string;
}

interface SimpleSelectProps {
  id?: string;
  ariaLabel?: string;
  value: string;
  onValueChange: (value: string) => void;
  options: SelectOption[];
  placeholder?: string;
  disabled?: boolean;
  required?: boolean;
  className?: string;
  contentClassName?: string;
}

export function SimpleSelect({
  id,
  ariaLabel,
  value,
  onValueChange,
  options,
  placeholder,
  disabled,
  required,
  className,
  contentClassName,
}: SimpleSelectProps) {
  const matchedValue =
    value !== "" && options.some((option) => option.value === value)
      ? value
      : null;

  return (
    <Select
      value={matchedValue}
      items={options}
      disabled={disabled}
      required={required}
      onValueChange={(nextValue) => onValueChange(nextValue ?? "")}
    >
      <SelectTrigger
        id={id}
        aria-label={ariaLabel}
        className={cn("min-w-36", className)}
      >
        <SelectValue placeholder={placeholder} />
      </SelectTrigger>
      <SelectContent className={contentClassName}>
        {options.map((option) => (
          <SelectItem key={option.value} value={option.value}>
            {option.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
