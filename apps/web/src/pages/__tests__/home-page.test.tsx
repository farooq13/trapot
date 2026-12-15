import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { BrowserRouter } from "react-router";

import { HomePage } from "@/pages/home-page";

describe("HomePage", () => {
  it("renders the headline and every section's heading", () => {
    render(
      <BrowserRouter>
        <HomePage />
      </BrowserRouter>,
    );

    expect(screen.getByRole("heading", { level: 1, name: /cannot break/i })).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { name: /four steps, enforced on-chain/i }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { name: /the mandate is the whole contract/i }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { name: /questions worth answering up front/i }),
    ).toBeInTheDocument();
  });
});
