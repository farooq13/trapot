import { z } from "zod";

/**
 * Validated environment. The process exits immediately with a clear message
 * if a required variable is missing or malformed, instead of failing later
 * with a confusing error deep in a request handler.
 */
const envSchema = z.object({
  NODE_ENV: z.enum(["development", "test", "production"]).default("development"),
  PORT: z.coerce.number().int().positive().default(4000),
  LOG_LEVEL: z.enum(["fatal", "error", "warn", "info", "debug", "trace"]).default("info"),
  // Added as later sprints need them (TRP-051 DATABASE_URL, TRP-052 REDIS_URL,
  // TRP-053 session secret): keeping the schema in step with .env.example
  // avoids the two silently drifting apart.
});

export type Env = z.infer<typeof envSchema>;

export function loadEnv(source: NodeJS.ProcessEnv = process.env): Env {
  const result = envSchema.safeParse(source);
  if (!result.success) {
    // Thrown, not logged-and-exited, so a test can assert on it instead of
    // the process dying mid test run.
    throw new Error(`Invalid environment configuration:\n${result.error.message}`);
  }
  return result.data;
}
