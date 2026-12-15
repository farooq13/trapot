import type { NextFunction, Request, Response } from "express";
import { ZodError } from "zod";

/** A deliberate, known failure (refused by name, not a 500). Route handlers
 * throw this instead of calling `res.status(...).json(...)` directly, so
 * every error response has the same shape. */
export class ApiError extends Error {
  constructor(
    public readonly status: number,
    message: string,
  ) {
    super(message);
    this.name = "ApiError";
  }
}

/**
 * The single place that turns a thrown error into an HTTP response.
 *
 * Must be registered last, after every route — Express only treats a
 * 4-argument function as error-handling middleware.
 */
export function errorHandler(
  error: unknown,
  req: Request,
  res: Response,
  _next: NextFunction,
): void {
  if (error instanceof ApiError) {
    res.status(error.status).json({ error: error.message });
    return;
  }
  if (error instanceof ZodError) {
    res.status(400).json({ error: "Invalid request", issues: error.issues });
    return;
  }

  // An error we did not anticipate: log it with the request id already
  // attached by requestLogger, but never leak its message to the client.
  req.log.error({ err: error }, "Unhandled error");
  res.status(500).json({ error: "Internal server error" });
}
