import { Link } from "react-router";

import { Button } from "@/components/ui/button";

export function NotFoundPage() {
  return (
    <div className="mx-auto flex max-w-xl flex-col items-center px-4 py-24 text-center">
      <p className="text-muted font-mono text-sm">404</p>
      <h1 className="font-display mt-2 text-2xl font-bold">This page doesn't exist</h1>
      <p className="text-muted mt-2">
        The page you're looking for was moved, renamed, or never existed.
      </p>
      <Button asChild className="mt-6">
        <Link to="/">Back home</Link>
      </Button>
    </div>
  );
}
