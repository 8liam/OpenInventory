/**
 * The page as a flat list, one entry per element in document order with its depth. Runs in the
 * page. What two correct builds may differ in is normalised: class order, generated ids (which
 * become the position of the element they point at) and asset fingerprints.
 */
export function dumpDom() {
  const ID_REFERENCES = new Set([
    "aria-labelledby",
    "aria-describedby",
    "aria-controls",
    "aria-activedescendant",
    "aria-owns",
    "aria-details",
    "for",
    "list",
    "popovertarget",
  ]);
  const PLAIN_ATTRIBUTES = new Set([
    "role",
    "type",
    "href",
    "title",
    "placeholder",
    "tabindex",
    "alt",
    "target",
    "rel",
    "name",
    "scope",
    "colspan",
    "rowspan",
    "maxlength",
    "min",
    "max",
    "step",
    "inputmode",
    "autocomplete",
    "enterkeyhint",
    "lang",
    "loading",
    "datetime",
    "popover",
    "draggable",
  ]);
  const FLAGS = [
    "disabled",
    "checked",
    "indeterminate",
    "readOnly",
    "required",
    "hidden",
    "inert",
    "open",
    "multiple",
    "selected",
  ];
  const SKIPPED_TAGS = new Set(["SCRIPT", "STYLE", "TEMPLATE", "NOSCRIPT"]);
  const SVG = "http://www.w3.org/2000/svg";
  const FINGERPRINT = /-[A-Za-z0-9_-]{8}(\.\w+)$/;

  const elements = [...document.body.querySelectorAll("*")].filter(
    (element) => !element.closest([...SKIPPED_TAGS].join(",")),
  );
  const position = new Map(elements.map((element, index) => [element, index]));

  const reference = (ids) =>
    ids
      .split(/\s+/)
      .map((id) => {
        const target = document.getElementById(id);
        return target ? `#${position.get(target) ?? "outside"}` : "missing";
      })
      .join(" ");
  const url = (value) => {
    if (value.startsWith("data:")) return value;
    const { origin, pathname, search, hash } = new URL(value, location.href);
    if (value.startsWith("#")) return reference(value.slice(1));
    return `${origin === location.origin ? "" : origin}${pathname.replace(FINGERPRINT, "$1")}${search}${hash}`;
  };
  /** `url(#id)` in an SVG paint points at a generated id too. */
  const paint = (value) =>
    value.replace(/url\(["']?#([^"')]+)["']?\)/g, (_, id) => `url(${reference(id)})`);

  const attributesOf = (element) => {
    const isSvg = element.namespaceURI === SVG;
    const kept = [];
    for (const { name, value } of element.attributes) {
      if (name === "class" || name === "id" || name === "style" || name === "xmlns") continue;
      if (ID_REFERENCES.has(name)) kept.push([name, reference(value)]);
      else if (name === "href" || name === "src" || name === "poster")
        kept.push([name, url(value)]);
      else if (isSvg) kept.push([name, paint(value)]);
      else if (PLAIN_ATTRIBUTES.has(name) || name.startsWith("aria-") || name.startsWith("data-"))
        kept.push([name, value]);
    }
    return Object.fromEntries(kept.sort(([a], [b]) => (a < b ? -1 : 1)));
  };

  const depthOf = (element) => {
    let depth = 0;
    for (let at = element.parentElement; at && at !== document.body; at = at.parentElement) depth++;
    return depth;
  };

  return {
    root: {
      attributes: Object.fromEntries(
        [...document.documentElement.attributes]
          .map(({ name, value }) => [name, value])
          .sort(([a], [b]) => (a < b ? -1 : 1)),
      ),
      title: document.title,
      path: location.pathname + location.search,
    },
    nodes: elements.map((element) => {
      const classes = [...element.classList].sort().join(" ");
      const attributes = attributesOf(element);
      const text = [...element.childNodes]
        .filter((node) => node.nodeType === Node.TEXT_NODE)
        .map((node) => node.data)
        .join("")
        .replace(/\s+/g, " ");
      const style = paint(element.style?.cssText ?? "");
      const flags = FLAGS.filter((flag) => element[flag] === true);
      const { scrollTop } = element;
      return {
        depth: depthOf(element),
        tag: element.tagName.toLowerCase(),
        ...(classes && { class: classes }),
        ...(Object.keys(attributes).length > 0 && { attributes }),
        ...(style && { style }),
        ...(flags.length > 0 && { flags }),
        ...(["INPUT", "TEXTAREA", "SELECT"].includes(element.tagName) && { value: element.value }),
        ...(text.trim() && { text }),
        ...(element === document.activeElement && { focused: true }),
        ...(scrollTop > 0 && { scrollTop: Math.round(scrollTop) }),
      };
    }),
  };
}
