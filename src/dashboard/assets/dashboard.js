"use strict";

const navigationToggle = document.querySelector("[data-menu-toggle]");
navigationToggle?.addEventListener("click", () => {
  const open = document.body.classList.toggle("navigation-open");
  navigationToggle.setAttribute("aria-expanded", String(open));
});
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    document.body.classList.remove("navigation-open");
    navigationToggle?.setAttribute("aria-expanded", "false");
  }
});

const search = document.querySelector("[data-server-search]");
search?.addEventListener("input", () => {
  const query = search.value.trim().toLocaleLowerCase();
  let visible = 0;
  document.querySelectorAll(".server-card").forEach((card) => {
    const match = card.textContent.toLocaleLowerCase().includes(query);
    card.hidden = !match;
    if (match) visible += 1;
  });
  const empty = document.querySelector("[data-search-empty]");
  if (empty) empty.hidden = visible > 0 || query.length === 0;
  const count = document.querySelector("[data-search-count]");
  if (count) count.textContent = `${visible} ${visible === 1 ? "server" : "servers"}`;
});

document.querySelectorAll("form[method='post']").forEach((form) => {
  form.addEventListener("submit", () => {
    // Browser validation has already succeeded when submit fires. Do not disable
    // inputs: their values must remain in the posted request.
    form.querySelectorAll("button:not([type='button']), input[type='submit']").forEach((button) => {
      button.setAttribute("aria-busy", "true");
      if (button.tagName === "BUTTON") button.textContent = "Saving…";
    });
  });
});
