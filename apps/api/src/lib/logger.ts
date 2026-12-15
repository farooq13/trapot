import { pino } from "pino";

/**
 * Structured (JSON) logging, so log lines can be queried and alerted on
 * instead of grepped. Never log request bodies, tokens or keys here — see
 * `src/middleware/request-logger.ts` for what is redacted on every request.
 */
export const logger = pino({
  level: process.env.LOG_LEVEL ?? "info",
  redact: ["req.headers.authorization", "req.headers.cookie"],
});
