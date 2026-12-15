import { Ban, ShieldHalf, SlidersHorizontal, Wallet } from "lucide-react";
import type { ComponentType } from "react";

import { Card, CardDescription, CardTitle } from "@/components/ui/card";

interface Step {
  icon: ComponentType<{ className?: string }>;
  title: string;
  description: string;
}

const STEPS: Step[] = [
  {
    icon: Wallet,
    title: "Fund a budget",
    description:
      "Deposit USDC into the agent's own balance. That amount is also the most it can ever lose — never your whole wallet.",
  },
  {
    icon: SlidersHorizontal,
    title: "Set the mandate",
    description:
      "Choose the allowed markets, the maximum trade size and the maximum loss. The agent's wallet can trade, but it can never withdraw.",
  },
  {
    icon: Ban,
    title: "Trade is checked, every time",
    description:
      "Before any swap, the program checks the mandate. A trade outside the rules is refused — there is no step where a human has to catch it.",
  },
  {
    icon: ShieldHalf,
    title: "Automatic halt",
    description:
      "The moment a sale brings the net realized loss to the mandate's limit, the program halts the agent in that same transaction.",
  },
];

export function HowItWorks() {
  return (
    <section id="how-it-works" className="border-border bg-surface/40 border-t">
      <div className="mx-auto max-w-6xl px-4 py-20 sm:px-6">
        <div className="mx-auto max-w-2xl text-center">
          <h2 className="font-display text-3xl font-bold tracking-tight sm:text-4xl">
            Four steps, enforced on-chain
          </h2>
          <p className="text-muted mt-3">
            Nothing here depends on an alert being seen in time. The rules live in the program the
            trade goes through.
          </p>
        </div>

        <ol className="mt-12 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
          {STEPS.map((step, index) => (
            <li key={step.title}>
              <Card className="h-full">
                <div className="mb-4 flex items-center justify-between">
                  <span className="bg-accent-muted text-accent flex size-10 items-center justify-center rounded-full">
                    <step.icon className="size-5" aria-hidden="true" />
                  </span>
                  <span className="text-muted font-mono text-xs" aria-hidden="true">
                    {String(index + 1).padStart(2, "0")}
                  </span>
                </div>
                <CardTitle>{step.title}</CardTitle>
                <CardDescription className="mt-2">{step.description}</CardDescription>
              </Card>
            </li>
          ))}
        </ol>
      </div>
    </section>
  );
}
