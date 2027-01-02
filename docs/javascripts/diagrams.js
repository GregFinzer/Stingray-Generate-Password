(() => {
  const diagrams = document.querySelectorAll("article pre.mermaid");
  const url = new URL(location.href);
  const selected = diagrams[Number(url.searchParams.get("diagram")) - 1];

  if (selected) {
    // Keep the diagram inside the article so Material renders it with the site theme.
    const viewer = document.createElement("div");
    viewer.style.cssText = `
      position: fixed;
      inset: 0;
      z-index: 100;
      overflow: auto;
      display: grid;
      align-items: center;
      background: var(--md-default-bg-color);
    `;
    document.body.style.overflow = "hidden";
    selected.closest("article").replaceChildren(viewer);
    viewer.append(selected);
    return;
  }

  url.hash = "";
  diagrams.forEach((diagram, index) => {
    const link = document.createElement("a");
    url.searchParams.set("diagram", index + 1);
    link.href = url.href;
    link.target = "_blank";
    link.rel = "noopener";
    link.title = "Open diagram in a new tab";
    link.setAttribute("aria-label", `Open diagram ${index + 1} in a new tab`);
    link.style.cssText = "display:block; color:inherit; cursor:zoom-in";
    diagram.replaceWith(link);
    link.append(diagram);
  });
})();
