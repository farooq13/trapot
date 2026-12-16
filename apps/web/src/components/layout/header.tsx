import { Link } from "react-router";

import { Button } from "@/components/ui/button";
import { Logo } from "@/components/layout/logo";
import { ThemeToggle } from "@/components/layout/theme-toggle";

export function Header() {
  return (
    <header className="border-border bg-background/80 sticky top-0 z-10 border-b backdrop-blur-sm">
      <div className="mx-auto flex h-16 max-w-6xl items-center justify-between px-4 sm:px-6">
        <Link to="/" className="flex items-center gap-2 rounded-md" aria-label="Trapot home">
          <Logo />
        </Link>
        <nav aria-label="Primary" className="text-muted hidden items-center gap-6 text-sm sm:flex">
          <a href="#how-it-works" className="hover:text-foreground transition-colors">
            How it works
          </a>
          <a href="#mandate" className="hover:text-foreground transition-colors">
            The mandate
          </a>
          <a href="#faq" className="hover:text-foreground transition-colors">
            FAQ
          </a>
        </nav>
        <div className="flex items-center gap-2">
          <ThemeToggle />
          {/* Wallet connection lands with TRP-041 (Sprint 2); this button is
           * a deliberate, disabled placeholder so the layout and spacing are
           * already correct once it becomes real. */}
          <Button size="sm" disabled title="Wallet connection arrives in Sprint 2" className="hover:cursor-pointer">
            Connect wallet
          </Button>
        </div>
      </div>
    </header>
  );
}
