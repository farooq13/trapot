import express, { type Express } from "express";
import helmet from "helmet";
import { rateLimit } from "express-rate-limit";

import { errorHandler } from "./middleware/error-handler.js";
import { requestLogger } from "./middleware/request-logger.js";
import { healthRouter } from "./routes/health.js";

/**
 * Builds the Express app without starting a listener, so tests (see
 * `src/__tests__/health.test.ts`) can exercise it directly with supertest —
 * no port, no process, no flakiness from a slow-to-bind socket.
 */
export function createApp(): Express {
  const app = express();

  // Hide the default "X-Powered-By: Express" header and set the other
  // conservative security headers (CSP-adjacent, no-sniff, etc.) in one call.
  app.use(helmet());
  app.use(express.json({ limit: "64kb" }));
  app.use(requestLogger);

  // A generous but real ceiling on every route: enough for normal use, low
  // enough to blunt a basic scripted abuse attempt. Per-route limits (e.g. a
  // stricter one on write endpoints) are added as those routes are built.
  app.use(
    rateLimit({
      windowMs: 60_000,
      limit: 120,
      standardHeaders: true,
      legacyHeaders: false,
    }),
  );

  app.use(healthRouter);

  app.use(errorHandler);

  return app;
}
