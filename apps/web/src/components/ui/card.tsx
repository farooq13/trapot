import { cn } from "@/lib/cn";
import type { HTMLAttributes } from "react";

/** A surface that groups related content, with consistent padding and radius. */
export function Card({ className, ...props }: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn("border-border bg-surface rounded-2xl border p-6 shadow-sm", className)}
      {...props}
    />
  );
}

export function CardTitle({ className, children, ...props }: HTMLAttributes<HTMLHeadingElement>) {
  // jsx-a11y's heading-has-content check can't see through a spread, since
  // `children` is destructured and passed explicitly below, every real
  // usage is visible to it as a normal <h3> with text content.
  return (
    <h3 className={cn("font-display text-lg font-semibold", className)} {...props}>
      {children}
    </h3>
  );
}

export function CardDescription({ className, ...props }: HTMLAttributes<HTMLParagraphElement>) {
  return <p className={cn("text-muted text-sm", className)} {...props} />;
}
