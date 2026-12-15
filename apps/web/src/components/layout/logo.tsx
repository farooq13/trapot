/** The Trapot wordmark, as an inline SVG so it stays crisp at any size and
 * needs no network request. */
export function Logo({ className }: { className?: string }) {
  return (
    <span className={className}>
      <span className="font-display text-lg font-bold tracking-tight">
        Trap<span className="text-accent">ot</span>
      </span>
    </span>
  );
}
