import assert from "node:assert/strict";
import { act, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import {
  DataTable,
  DisclosurePanel,
  DisclosureArrow,
  useSectionExpansion,
  Accordion,
  AccordionTrigger,
  AccordionItem,
  AccordionContent,
} from "@eunomia/ui";
import { JsonTable } from "@eunomia/ui/json";
const root = createRoot(document.querySelector("#root")!);
function Demo({ keys }: { keys: string[] }) {
  const { allExpanded, toggleAll, isExpanded, setSection } = useSectionExpansion(keys);
  return (
    <>
      <button id="all" onClick={toggleAll}>
        {allExpanded ? "collapse" : "expand"}
      </button>
      {keys.map((k) => (
        <div key={k}>
          <button
            id={"b" + k}
            onClick={() => setSection(k, !isExpanded(k))}
            aria-expanded={isExpanded(k)}
          >
            <DisclosureArrow open={isExpanded(k)} />
          </button>
          <DisclosurePanel id={k} open={isExpanded(k)} unmountOnClose>
            <input />
          </DisclosurePanel>
        </div>
      ))}
    </>
  );
}
const render = (v: ReactNode) =>
  act(() => {
    root.render(v);
  });
const q = (s: string) => document.querySelector<HTMLElement>(s)!;
const click = (s: string) => act(() => q(s).click());
(async () => {
  render(<Demo keys={["a", "b"]} />);
  assert(q("#a").hasAttribute("inert"));
  assert(!q("#a input"));
  click("#ba");
  assert(!q("#a").hasAttribute("inert"));
  click("#bb");
  assert.equal(q("#all").textContent, "collapse");
  click("#ba");
  assert.equal(q("#all").textContent, "expand");
  render(<Demo keys={["a"]} />);
  click("#all");
  click("#all");
  render(<Demo keys={["a", "b"]} />);
  assert.equal(q("#bb").getAttribute("aria-expanded"), "true");
  for (let i = 0; i < 15; i++) {
    click("#ba");
    assert.equal(q("#ba svg").dataset.open, q("#a").dataset.open);
  }
  click("#all");
  assert(q("#a").hasAttribute("inert"));
  await act(async () => {
    await new Promise((r) => setTimeout(r, 210));
  });
  assert(!q("#a input"));
  render(<JsonTable rawToggle={false} value={{ x: { y: { test: 123 } } }} />);
  const nested = "td td button";
  click(nested);
  assert(q("td td td"));
  click("td button");
  click("td button");
  assert.equal(q(nested).getAttribute("aria-expanded"), "true");
  render(
    <Accordion type="single" collapsible>
      <AccordionItem value="a">
        <AccordionTrigger>
          <svg id="extra" />
          Header
        </AccordionTrigger>
        <AccordionContent>Content</AccordionContent>
      </AccordionItem>
    </Accordion>,
  );
  q("button").focus();
  click("button");
  assert.equal(document.activeElement, q("button"));
  assert.equal(q("button").getAttribute("aria-expanded"), "true");
  assert.equal(q("button .ymir-arrow").getAttribute("aria-hidden"), "true");
  assert(!q("#extra").classList.contains("ymir-arrow"));
  click("button");
  assert.equal(q("button").getAttribute("aria-expanded"), "false");
  let rows = 0,
    actions = 0;
  render(
    <DataTable
      data={[{ id: "one" }]}
      hideToolbar
      keyExtractor={(r) => r.id}
      onRowClick={() => rows++}
      columns={[
        { header: "ID", accessorKey: "id" },
        {
          header: "Actions",
          cell: () => (
            <>
              <button onClick={() => actions++}>
                <svg id="icon" />
              </button>
              <details>
                <summary>Info</summary>More
              </details>
            </>
          ),
        },
      ]}
    />,
  );
  act(() => {
    q("#icon").dispatchEvent(new window.MouseEvent("click", { bubbles: true }));
  });
  click("summary");
  assert(q("details").hasAttribute("open"));
  assert.equal(actions, 1);
  assert.equal(rows, 0);
  click("tbody td");
  assert.equal(rows, 1);
  act(() => root.unmount());
  console.log("PASS", process.cwd());
  process.exit(0);
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
