import { motion } from "motion/react";
import { ArrowRight } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { MandateVisual } from "@/components/sections/mandate-visual";

export function Hero() {
  return (
    <section className="relative overflow-hidden">
      {/* A soft radial glow behind the hero only — decorative, so it is
       * hidden from assistive technology and ignored by hit-testing. */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-x-0 -top-40 -z-10 h-[32rem] bg-[radial-gradient(ellipse_at_top,_var(--color-accent-muted),_transparent_70%)] opacity-60"
      />
      <div className="mx-auto grid max-w-6xl gap-12 px-4 py-20 sm:px-6 lg:grid-cols-[1.1fr_0.9fr] lg:items-center lg:py-28">
        <motion.div
          initial={{ opacity: 0, y: 16 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, ease: "easeOut" }}
        >
          <Badge tone="accent" className="mb-5">
            Non-custodial · Solana devnet proof of concept
          </Badge>
          <h1 className="font-display text-4xl leading-tight font-bold tracking-tight sm:text-5xl">
            Give your trading agent a budget it <span className="text-accent">cannot break.</span>
          </h1>
          <p className="text-muted mt-5 max-w-xl text-lg">
            Trapot funds a trading agent with a limited amount of USDC and a mandate: which markets,
            how much leverage, how big a trade. Lose too much, and the program halts the agent
            itself — before anyone has to notice.
          </p>
          <div className="mt-8 flex flex-wrap items-center gap-3">
            <Button size="lg" disabled title="Agent creation arrives in Sprint 3">
              Create an agent
              <ArrowRight className="size-4" aria-hidden="true" />
            </Button>
            <Button size="lg" variant="secondary" asChild>
              <a href="#how-it-works">See how it works</a>
            </Button>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, scale: 0.96 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ duration: 0.5, delay: 0.15, ease: "easeOut" }}
          className="flex justify-center lg:justify-end"
        >
          <MandateVisual />
        </motion.div>
      </div>
    </section>
  );
}
