import { pinoHttp } from "pino-http";
import { randomUUID } from "node:crypto";

import { logger } from "../lib/logger.js";

/**
 * One structured log line per request/response pair, with a request id that
 * a client can also read back from the `x-request-id` response header — the
 * thread to pull on when a trader reports "my transaction failed" and we
 * need to find the exact request in the logs.
 */
export const requestLogger = pinoHttp({
  logger,
  genReqId: (req, res) => {
    const existing = req.headers["x-request-id"];
    const id = typeof existing === "string" ? existing : randomUUID();
    res.setHeader("x-request-id", id);
    return id;
  },
});
