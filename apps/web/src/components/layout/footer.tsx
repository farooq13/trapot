export function Footer() {
  return (
    <footer className="border-border border-t">
      <div className="text-muted mx-auto flex max-w-6xl flex-col items-center gap-2 px-4 py-8 text-sm sm:flex-row sm:justify-between sm:px-6">
        <p>© {new Date().getFullYear()} Trapot. Devnet proof of concept — not financial advice.</p>
        <a
          href="https://github.com/"
          target="_blank"
          rel="noreferrer"
          className="hover:text-foreground rounded-md transition-colors"
        >
          Source on GitHub
        </a>
      </div>
    </footer>
  );
}
