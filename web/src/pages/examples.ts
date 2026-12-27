import { EXAMPLE_GROUPS } from "../content/examples.ts";
import { withLanguage } from "../site/start.ts";
import { byId } from "../ui/dom.ts";
import { showcase } from "../ui/showcase.ts";

const place = byId("examples", HTMLElement);
withLanguage(place, ({ tokenizer }) => {
  place.append(showcase(EXAMPLE_GROUPS, tokenizer, "../"));
});
