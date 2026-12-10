(() => {
  const THEME_KEY = "livehub.brief.theme";
  const root = document.documentElement;
  const choices = Array.from(document.querySelectorAll("[data-theme-choice]"));

  function storedTheme() {
    try {
      const value = localStorage.getItem(THEME_KEY);
      return value === "light" || value === "dark" ? value : "auto";
    } catch {
      return "auto";
    }
  }

  function applyTheme(choice) {
    if (choice === "light" || choice === "dark") {
      root.dataset.theme = choice;
    } else {
      root.removeAttribute("data-theme");
    }
    try {
      localStorage.setItem(THEME_KEY, choice);
    } catch {
      /* localStorage may be unavailable in private/file contexts */
    }
    for (const button of choices) {
      const active = button.dataset.themeChoice === choice;
      button.setAttribute("aria-pressed", String(active));
      button.title =
        button.dataset.themeChoice === "auto"
          ? "跟随系统主题"
          : button.dataset.themeChoice === "light"
            ? "浅色主题"
            : "深色主题";
    }
  }

  for (const button of choices) {
    button.addEventListener("click", () => applyTheme(button.dataset.themeChoice));
  }
  applyTheme(storedTheme());

  // Reading progress
  const progress = document.querySelector("#progress-bar");
  function updateProgress() {
    if (!progress) return;
    const max = document.documentElement.scrollHeight - window.innerHeight;
    const ratio = max > 0 ? Math.min(1, Math.max(0, window.scrollY / max)) : 0;
    progress.style.width = `${(ratio * 100).toFixed(2)}%`;
  }
  window.addEventListener("scroll", updateProgress, { passive: true });
  window.addEventListener("resize", updateProgress);
  updateProgress();

  // Active table of contents
  const tocLinks = Array.from(document.querySelectorAll(".toc a[href^='#']"));
  const sections = tocLinks
    .map((link) => document.querySelector(link.getAttribute("href")))
    .filter(Boolean);

  if ("IntersectionObserver" in window && sections.length > 0) {
    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((entry) => entry.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible.length === 0) return;
        const id = `#${visible[0].target.id}`;
        for (const link of tocLinks) {
          link.classList.toggle("active", link.getAttribute("href") === id);
        }
      },
      { rootMargin: "-18% 0px -70% 0px", threshold: [0, 1] },
    );
    for (const section of sections) observer.observe(section);
  }

  // Copy buttons for code blocks
  for (const block of document.querySelectorAll(".code-block")) {
    const pre = block.querySelector("pre");
    if (!pre) continue;
    let head = block.querySelector(".code-head");
    if (!head) {
      head = document.createElement("div");
      head.className = "code-head";
      head.innerHTML = "<span>code</span>";
      block.prepend(head);
    }
    const button = document.createElement("button");
    button.type = "button";
    button.className = "copy-btn";
    button.textContent = "复制";
    button.addEventListener("click", async () => {
      const text = pre.innerText;
      try {
        await navigator.clipboard.writeText(text);
        button.textContent = "已复制";
      } catch {
        const range = document.createRange();
        range.selectNodeContents(pre);
        const selection = window.getSelection();
        selection?.removeAllRanges();
        selection?.addRange(range);
        button.textContent = "已选中";
      }
      window.setTimeout(() => {
        button.textContent = "复制";
      }, 1400);
    });
    head.append(button);
  }

  // Mobile sidebar
  const navToggle = document.querySelector(".nav-toggle");
  const sidebar = document.querySelector(".sidebar");
  if (navToggle && sidebar) {
    navToggle.addEventListener("click", () => {
      const open = sidebar.classList.toggle("open");
      navToggle.setAttribute("aria-expanded", String(open));
    });
    for (const link of sidebar.querySelectorAll("a")) {
      link.addEventListener("click", () => {
        if (window.matchMedia("(max-width: 960px)").matches) {
          sidebar.classList.remove("open");
          navToggle.setAttribute("aria-expanded", "false");
        }
      });
    }
  }

  // Respect reduced motion when jumping to anchor
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  document.addEventListener("click", (event) => {
    const anchor = event.target.closest("a[href^='#']");
    if (!anchor || reduced.matches) return;
    const target = document.querySelector(anchor.getAttribute("href"));
    if (!target) return;
    event.preventDefault();
    target.scrollIntoView({ behavior: "smooth", block: "start" });
    history.replaceState(null, "", anchor.getAttribute("href"));
  });
})();
