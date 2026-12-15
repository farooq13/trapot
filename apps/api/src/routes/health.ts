import { Router, type Router as RouterType } from "express";

// Annotated explicitly: with `declaration: true`, tsc must name this type in
// the emitted .d.ts, and pnpm's nested node_modules layout makes the
// inferred type unnameable without this.
export const healthRouter: RouterType = Router();

/**
 * Liveness/readiness probe. Deliberately dependency-free (no database, no
 * RPC call) so it answers even while those are degraded, which is exactly
 * when an uptime check or a load balancer needs a fast, honest "the process
 * itself is up".
 */
healthRouter.get("/health", (_req, res) => {
  res.status(200).json({ status: "ok", uptimeSeconds: Math.round(process.uptime()) });
});
