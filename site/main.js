// Tiroir · site vitrine. Trois choses : la démo de rangement, le lien de téléchargement
// direct vers la dernière version, et le filet sous la navigation au défilement.

(() => {
  const REPO = "YTWayZix/logiciel-taskbar";
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;

  // ---------- Navigation ----------
  const nav = document.querySelector(".nav");
  const onScroll = () => nav.classList.toggle("scrolled", scrollY > 8);
  addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  // ---------- Téléchargement : lien direct vers l'installateur de la dernière version ----------
  // Sans réseau ou au-delà du quota de l'API, les liens restent sur la page des versions.
  fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } })
    .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
    .then((release) => {
      const setup = (release.assets || []).find((a) => /_x64-setup\.exe$/.test(a.name));
      if (setup) document.querySelectorAll("[data-download]").forEach((a) => (a.href = setup.browser_download_url));
      const v = String(release.tag_name || "").replace(/^v/, "");
      if (v) document.querySelectorAll("[data-version]").forEach((s) => (s.textContent = `Version ${v}`));
    })
    .catch(() => {});

  // ---------- Démo ----------
  const demo = document.getElementById("demo");
  if (!demo) return;
  const bar = demo.querySelector(".taskbar");
  const popup = demo.querySelector(".popup");
  const popupTitle = popup.querySelector(".popup-title");
  const popupGrid = popup.querySelector(".popup-grid");
  const toggle = demo.querySelector("[data-toggle]");
  const count = demo.querySelector("[data-count]");
  const countLabel = demo.querySelector(".count-label");

  const FOLDER = '<svg viewBox="0 0 24 24"><path d="M3 7.5A1.5 1.5 0 0 1 4.5 6h4l2 2h9A1.5 1.5 0 0 1 21 9.5v8a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 17.5z"/></svg>';
  const GLOBE = '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.5 2.6 2.5 14.4 0 17M12 3.5c-2.5 2.6-2.5 14.4 0 17"/></svg>';

  // Noms d'exemple, tuiles à lettre : la démo montre le geste, pas les logos.
  const GROUPS = [
    { id: "travail", name: "Travail", apps: [["Outlook", "O", "#0f6cbd"], ["Teams", "T", "#5b5fc7"], ["Excel", "X", "#107c41"], ["Word", "W", "#185abd"], ["Notion", "N", "#2b2b2b"]] },
    { id: "jeux", name: "Jeux", apps: [["Steam", "S", "#1b2838"], ["Discord", "D", "#5865f2"], ["Roblox", "R", "#e2231a"], ["FiveM", "F", "#f40552"], ["Epic Games", "E", "#3a3a3a"]] },
    { id: "creation", name: "Création", apps: [["Figma", "F", "#a259ff"], ["Photoshop", "Ps", "#0a2a4a"], ["Blender", "B", "#e87d0d"], ["OBS", "O", "#302e31"], ["Audacity", "A", "#f0a020"]] },
  ];
  const FIXED = [["Explorateur", FOLDER, "#e8a93a"], ["Navigateur", GLOBE, "#2f7de1"]];
  // Ordre « en vrac » : les groupes mélangés, comme une barre remplie au fil des installations.
  const MESS = ["jeux:0", "travail:0", "creation:0", "jeux:1", "travail:1", "travail:2", "creation:1", "jeux:2", "travail:3", "creation:2", "jeux:3", "creation:3", "travail:4", "jeux:4", "creation:4"];

  const tile = (letter, color) => `<span class="app-tile" style="--c:${color}">${letter}</span>`;
  const make = (tag, cls, html) => {
    const el = document.createElement(tag);
    el.className = cls;
    el.innerHTML = html;
    return el;
  };

  // Éléments : icônes fixes, icônes d'applications, et un bouton par groupe.
  const fixed = FIXED.map(([name, svg, c]) => {
    const el = make("span", "tb-item", tile(svg, c));
    el.title = name;
    bar.append(el);
    return el;
  });
  const apps = MESS.map((key, i) => {
    const [gid, idx] = key.split(":");
    const g = GROUPS.find((x) => x.id === gid);
    const [name, letter, c] = g.apps[Number(idx)];
    const el = make("span", "tb-item", tile(letter, c));
    el.title = name;
    el.style.setProperty("--delay", `${i * 22}ms`);
    bar.append(el);
    return { el, gid, idx: Number(idx) };
  });
  const groups = GROUPS.map((g) => {
    const el = make("button", "tb-item tb-group", `<span class="mini">${g.apps.slice(0, 4).map((a) => `<i style="--c:${a[2]}"></i>`).join("")}</span>`);
    el.type = "button";
    el.setAttribute("aria-label", `Groupe ${g.name}`);
    el.setAttribute("aria-expanded", "false");
    el.setAttribute("aria-controls", "demo-popup");
    el.tabIndex = -1;
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      open === g.id ? closePopup() : openPopup(g.id);
      interacted = true;
    });
    bar.append(el);
    return { el, g };
  });

  let state = "mess";
  let open = null;
  let interacted = false;
  let perGroup = 5;
  let size = 44;

  const GAP = 6;
  const slots = (n, w) => {
    const total = n * size + (n - 1) * GAP;
    const start = (w - total) / 2;
    return Array.from({ length: n }, (_, i) => start + i * (size + GAP));
  };

  function layout() {
    const w = bar.clientWidth;
    // Petits écrans : trois applications par groupe, pour garder des icônes lisibles.
    perGroup = w < 560 ? 3 : 5;
    const shown = apps.filter((a) => a.idx < perGroup);
    const messCount = FIXED.length + shown.length;
    size = Math.max(24, Math.min(44, Math.floor((w - 24) / messCount) - GAP));
    demo.style.setProperty("--icon", `${size}px`);

    const messX = slots(messCount, w);
    const tidyX = slots(FIXED.length + GROUPS.length, w);
    const tidy = state === "tidy";

    fixed.forEach((el, i) => (el.style.transform = `translateX(${(tidy ? tidyX : messX)[i]}px)`));
    let m = FIXED.length;
    apps.forEach((a) => {
      const visible = a.idx < perGroup;
      a.el.style.display = visible ? "" : "none";
      if (!visible) return;
      const gx = tidyX[FIXED.length + GROUPS.findIndex((g) => g.id === a.gid)];
      a.el.style.transform = tidy ? `translateX(${gx}px) scale(0.3)` : `translateX(${messX[m]}px)`;
      a.el.style.opacity = tidy ? "0" : "1";
      m++;
    });
    groups.forEach((g, i) => {
      g.el.style.transform = `translateX(${tidyX[FIXED.length + i]}px) scale(${tidy ? 1 : 0.5})`;
      g.el.tabIndex = tidy ? 0 : -1;
    });
    count.textContent = String(tidy ? FIXED.length + GROUPS.length : messCount);
    countLabel.textContent = tidy ? "Après" : "Avant";
    if (open) placePopup();
  }

  function placePopup() {
    const g = groups.find((x) => x.g.id === open);
    const w = demo.clientWidth;
    const pw = popup.offsetWidth;
    const barTop = bar.offsetTop;
    const gx = new DOMMatrixReadOnly(getComputedStyle(g.el).transform).m41;
    const left = Math.max(12, Math.min(gx + size / 2 - pw / 2, w - pw - 12));
    popup.style.left = `${left}px`;
    popup.style.top = `${barTop - popup.offsetHeight - 12}px`;
  }

  function openPopup(id) {
    const { g, el } = groups.find((x) => x.g.id === id);
    groups.forEach((x) => x.el.setAttribute("aria-expanded", String(x.el === el)));
    popupTitle.textContent = g.name;
    popupGrid.innerHTML = g.apps
      .slice(0, perGroup === 3 ? 3 : 5)
      .map(([name, letter, c]) => `<li>${tile(letter, c)}<span>${name}</span></li>`)
      .join("");
    popup.hidden = false;
    open = id;
    placePopup();
  }

  function closePopup() {
    popup.hidden = true;
    open = null;
    groups.forEach((x) => x.el.setAttribute("aria-expanded", "false"));
  }

  function setState(next) {
    state = next;
    demo.dataset.state = next;
    toggle.textContent = next === "tidy" ? "Tout ressortir" : "Ranger la barre";
    toggle.setAttribute("aria-pressed", String(next === "tidy"));
    if (next === "mess") closePopup();
    layout();
  }

  toggle.addEventListener("click", () => {
    interacted = true;
    setState(state === "tidy" ? "mess" : "tidy");
  });
  document.addEventListener("click", (e) => {
    if (open && !popup.contains(e.target)) closePopup();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && open) {
      const g = groups.find((x) => x.g.id === open);
      closePopup();
      g.el.focus();
    }
  });

  // Pas d'animation au premier placement ni pendant un redimensionnement.
  const still = (fn) => {
    demo.classList.add("still");
    fn();
    requestAnimationFrame(() => requestAnimationFrame(() => demo.classList.remove("still")));
  };
  still(layout);
  new ResizeObserver(() => still(layout)).observe(bar);

  // Le rangement se joue une fois, quand la démo apparaît, si personne n'a encore touché.
  const io = new IntersectionObserver(
    (entries) => {
      if (!entries.some((e) => e.isIntersecting)) return;
      io.disconnect();
      setTimeout(() => {
        if (interacted) return;
        setState("tidy");
        setTimeout(() => !interacted && openPopup("jeux"), reduced ? 0 : 900);
      }, reduced ? 0 : 1200);
    },
    { threshold: 0.6 },
  );
  io.observe(demo);
})();
