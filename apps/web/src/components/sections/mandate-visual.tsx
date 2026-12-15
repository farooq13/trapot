import { motion } from "motion/react";
import { ShieldCheck, TrendingDown, TrendingUp } from "lucide-react";
import { useEffect, useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Card } from "@/components/ui/card";

interface SimulatedTrade {
  id: number;
  result: number;
}

const MAX_LOSS = 100;

/**
 * A small, self-contained animation of the one idea the whole product rests
 * on: trades happen, losses accumulate, and the moment they reach the
 * mandate's limit the agent halts itself — automatically, not because
 * anyone noticed in time. It loops on a fixed, seeded script (no real
 * randomness) so it reads the same way on every visit and never needs
 * network access.
 */
const SCRIPT: number[] = [18, -12, 24, -31, -29, -9, 14, -27, -19, -8];

export function MandateVisual() {
  const [trades, setTrades] = useState<SimulatedTrade[]>([]);
  const [halted, setHalted] = useState(false);

  useEffect(() => {
    // `trades` and `halted` already start at their reset values (see the
    // `useState` calls above), and this effect has no dependencies, so there
    // is nothing to reset here — only to animate.
    let cancelled = false;
    let netResult = 0;
    let stopped = false;

    // Play the script one trade at a time. Once the simulated net realized
    // result would breach the mandate's maximum loss, stop adding trades
    // entirely — mirroring the real program, which refuses every trade after
    // the one that triggers the halt.
    void SCRIPT.reduce<Promise<void>>(
      (chain, result, index) =>
        chain.then(
          () =>
            new Promise((resolve) => {
              setTimeout(() => {
                if (cancelled || stopped) return resolve();
                netResult += result;
                setTrades((prev) => [...prev, { id: index, result }]);
                if (-netResult >= MAX_LOSS) {
                  setHalted(true);
                  stopped = true;
                }
                resolve();
              }, 650);
            }),
        ),
      Promise.resolve(),
    );

    return () => {
      cancelled = true;
    };
  }, []);

  const netResult = trades.reduce((sum, t) => sum + t.result, 0);
  const lossUsed = Math.min(100, Math.round((Math.max(0, -netResult) / MAX_LOSS) * 100));

  return (
    <Card className="bg-surface-raised w-full max-w-sm">
      <div className="mb-4 flex items-center justify-between">
        <span className="font-display text-muted text-sm font-semibold">Agent #1 · Live</span>
        <Badge tone={halted ? "danger" : "success"}>{halted ? "Halted" : "Active"}</Badge>
      </div>

      <div className="space-y-2" aria-live="polite">
        {trades.slice(-4).map((trade) => (
          <motion.div
            key={trade.id}
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            className="bg-surface flex items-center justify-between rounded-lg px-3 py-2 text-sm"
          >
            <span className="text-muted flex items-center gap-2">
              {trade.result >= 0 ? (
                <TrendingUp className="text-success size-4" aria-hidden="true" />
              ) : (
                <TrendingDown className="text-danger size-4" aria-hidden="true" />
              )}
              Trade
            </span>
            <span className={trade.result >= 0 ? "text-success" : "text-danger"}>
              {trade.result >= 0 ? "+" : ""}
              {trade.result.toFixed(2)} USDC
            </span>
          </motion.div>
        ))}
      </div>

      <div className="mt-5">
        <div className="text-muted mb-1.5 flex items-center justify-between text-xs">
          <span>Loss budget used</span>
          <span>{lossUsed}%</span>
        </div>
        <div className="bg-surface h-2 overflow-hidden rounded-full" role="presentation">
          <motion.div
            className={halted ? "bg-danger h-full" : "bg-accent h-full"}
            animate={{ width: `${lossUsed}%` }}
            transition={{ type: "spring", stiffness: 120, damping: 20 }}
          />
        </div>
      </div>

      {halted && (
        <motion.p
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          className="bg-danger/10 text-danger mt-4 flex items-start gap-2 rounded-lg p-3 text-sm"
        >
          <ShieldCheck className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
          The mandate's loss limit was reached. The program refuses every further trade — no keeper
          or trader action was needed.
        </motion.p>
      )}
    </Card>
  );
}
