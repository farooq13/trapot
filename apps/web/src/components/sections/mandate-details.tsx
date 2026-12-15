import { Card } from "@/components/ui/card";

const RULES: Array<{ label: string; detail: string }> = [
  { label: "Maximum trade size", detail: "The largest USDC amount a single buy may spend." },
  {
    label: "Maximum loss",
    detail: "The net realized loss, in USDC, at which the agent is halted.",
  },
  {
    label: "Allowed venue",
    detail: "Trades route only through the one swap program the protocol allows.",
  },
  {
    label: "Token criteria",
    detail: "The agent only buys tokens whose mint and freeze authorities are revoked.",
  },
  { label: "Expiry", detail: "After this time, the agent wallet can no longer trade." },
  { label: "Guardian", detail: "An optional second wallet that can pause the agent on its own." },
];

export function MandateDetails() {
  return (
    <section id="mandate" className="mx-auto max-w-6xl px-4 py-20 sm:px-6">
      <div className="grid gap-12 lg:grid-cols-[0.9fr_1.1fr] lg:items-start">
        <div>
          <h2 className="font-display text-3xl font-bold tracking-tight sm:text-4xl">
            The mandate is the whole contract
          </h2>
          <p className="text-muted mt-4">
            A trader sets these once, when the agent is created. From then on, they are not a
            setting the agent reads — they are checks the program runs before it lets anything
            happen.
          </p>
          <p className="text-muted mt-4 text-sm">
            This is a devnet proof of concept. See the full specification for every requirement and
            instruction it implements.
          </p>
        </div>

        <dl className="grid gap-4 sm:grid-cols-2">
          {RULES.map((rule) => (
            <Card key={rule.label} className="bg-surface-raised">
              <dt className="font-display text-sm font-semibold">{rule.label}</dt>
              <dd className="text-muted mt-1.5 text-sm">{rule.detail}</dd>
            </Card>
          ))}
        </dl>
      </div>
    </section>
  );
}
