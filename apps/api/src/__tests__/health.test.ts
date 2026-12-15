import request from "supertest";
import { describe, expect, it } from "vitest";

import { createApp } from "../app.js";

describe("GET /health", () => {
  it("returns 200 with an ok status", async () => {
    const app = createApp();

    const response = await request(app).get("/health");

    // supertest types `response.body` as `any`; narrowing it to the shape
    // this route actually returns keeps the assertions themselves type-safe.
    const body = response.body as { status: string; uptimeSeconds: number };

    expect(response.status).toBe(200);
    expect(body).toMatchObject({ status: "ok" });
    expect(typeof body.uptimeSeconds).toBe("number");
  });

  it("echoes a provided x-request-id back on the response", async () => {
    const app = createApp();

    const response = await request(app).get("/health").set("x-request-id", "test-req-1");

    expect(response.headers["x-request-id"]).toBe("test-req-1");
  });
});
