import { Faq } from "@/components/sections/faq";
import { Hero } from "@/components/sections/hero";
import { HowItWorks } from "@/components/sections/how-it-works";
import { MandateDetails } from "@/components/sections/mandate-details";

export function HomePage() {
  return (
    <>
      <Hero />
      <HowItWorks />
      <MandateDetails />
      <Faq />
    </>
  );
}
