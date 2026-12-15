const QUESTIONS: Array<{ question: string; answer: string }> = [
  {
    question: "Does Trapot ever hold my private key?",
    answer:
      "No. The agent wallet is a separate keypair you register in the mandate, and it can never withdraw funds — only trade within the rules you set.",
  },
  {
    question: "What stops the agent from losing everything?",
    answer:
      "Two things: the budget you fund is the most it can ever lose, and the program checks the mandate before every trade, halting the agent the instant the loss limit is reached.",
  },
  {
    question: "What happens after a halt?",
    answer:
      "The agent can no longer trade or receive funds. You can still sell any open position yourself and withdraw once the agent holds none.",
  },
  {
    question: "Which networks does this run on?",
    answer:
      "Trapot trades Solana-based assets only — spot tokens, including newly launched ones, plus perps and synthetic markets on Solana venues.",
  },
];

export function Faq() {
  return (
    <section id="faq" className="border-border bg-surface/40 border-t">
      <div className="mx-auto max-w-3xl px-4 py-20 sm:px-6">
        <h2 className="font-display text-center text-3xl font-bold tracking-tight sm:text-4xl">
          Questions worth answering up front
        </h2>
        <dl className="mt-10 space-y-6">
          {QUESTIONS.map((item) => (
            <div key={item.question} className="border-border border-b pb-6 last:border-none">
              <dt className="font-display font-semibold">{item.question}</dt>
              <dd className="text-muted mt-2 text-sm">{item.answer}</dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  );
}
