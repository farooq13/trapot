import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import { Button } from "@/components/ui/button";

describe("Button", () => {
  it("renders its label and responds to a click", async () => {
    const handleClick = vi.fn();
    render(<Button onClick={handleClick}>Create an agent</Button>);

    const button = screen.getByRole("button", { name: "Create an agent" });
    await userEvent.click(button);

    expect(handleClick).toHaveBeenCalledOnce();
  });

  it("is not clickable when disabled", async () => {
    const handleClick = vi.fn();
    render(
      <Button disabled onClick={handleClick}>
        Connect wallet
      </Button>,
    );

    const button = screen.getByRole("button", { name: "Connect wallet" });
    expect(button).toBeDisabled();
    await userEvent.click(button);
    expect(handleClick).not.toHaveBeenCalled();
  });
});
