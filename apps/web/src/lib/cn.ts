import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

/**
 * Merge Tailwind class names, with later classes winning conflicts.
 *
 * Every component below builds its class list with this instead of plain
 * string concatenation, so a caller can override a default (e.g. widen a
 * button) without fighting specificity or duplicate utility classes.
 */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
