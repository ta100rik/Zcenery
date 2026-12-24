// Zcenery site: mobile menu, picture viewer and the help search. No tracking.
(function () {
  var toggle = document.querySelector(".menu-toggle");
  var nav = document.getElementById("nav");
  if (toggle && nav) {
    toggle.addEventListener("click", function () {
      var open = nav.classList.toggle("open");
      toggle.setAttribute("aria-expanded", String(open));
    });
    nav.addEventListener("click", function (e) {
      if (e.target.tagName === "A") { nav.classList.remove("open"); toggle.setAttribute("aria-expanded", "false"); }
    });
  }

  // Download Studio buttons fetch the Windows installer straight away. Studio for Mac, Linux and the Pi comes
  // from us during the beta, so on those systems the buttons go to the download section instead.
  if (!/Windows/i.test(navigator.userAgent)) {
    document.querySelectorAll("a.dl-studio").forEach(function (a) { a.href = a.getAttribute("data-more") || "#download"; });
  }

  var year = document.getElementById("year");
  if (year) year.textContent = String(new Date().getFullYear());

  // Pictures open big in a viewer with zoom: wheel, + and −, double-click, drag to move, pinch on touch;
  // arrows or ← → go to the other pictures on the page, Esc closes. Our own code, no third party.
  var pics = Array.prototype.filter.call(document.querySelectorAll("main img"), function (im) {
    return !im.closest(".dl, .logo, .show-stage, header, footer");
  });
  if (pics.length) {
    var NLb = document.documentElement.lang === "nl";
    var L = NLb ? { close: "Sluiten", zin: "Inzoomen", zout: "Uitzoomen", fit: "Passend maken", prev: "Vorige", next: "Volgende", view: "Bekijk groot" }
                : { close: "Close", zin: "Zoom in", zout: "Zoom out", fit: "Fit to screen", prev: "Previous", next: "Next", view: "View large" };
    var box = document.createElement("div");
    box.className = "lb"; box.hidden = true;
    box.setAttribute("role", "dialog"); box.setAttribute("aria-modal", "true"); box.setAttribute("aria-label", L.view);
    box.innerHTML = '<div class="lb-stage"><img alt=""></div>' +
      '<div class="lb-bar"><button data-a="out" aria-label="' + L.zout + '">−</button><button data-a="fit" aria-label="' + L.fit + '">⤢</button>' +
      '<button data-a="in" aria-label="' + L.zin + '">+</button><button data-a="close" aria-label="' + L.close + '">✕</button></div>' +
      '<button class="lb-nav lb-prev" data-a="prev" aria-label="' + L.prev + '">‹</button><button class="lb-nav lb-next" data-a="next" aria-label="' + L.next + '">›</button>' +
      '<p class="lb-cap"></p>';
    document.body.appendChild(box);
    var stage = box.querySelector(".lb-stage"), big = stage.querySelector("img"), cap = box.querySelector(".lb-cap");
    var at = 0, z = 1, x = 0, y = 0, back = null, ptrs = {}, last = null, pinch = 0;
    var draw = function () { big.style.transform = "translate(" + x + "px," + y + "px) scale(" + z + ")"; box.classList.toggle("zoomed", z > 1); };
    var zoom = function (to, cx, cy) {
      to = Math.min(8, Math.max(1, to));
      var r = stage.getBoundingClientRect();
      cx = cx === undefined ? r.width / 2 : cx - r.left; cy = cy === undefined ? r.height / 2 : cy - r.top;
      var ox = cx - r.width / 2, oy = cy - r.height / 2;
      x = ox - (ox - x) * to / z; y = oy - (oy - y) * to / z; z = to;
      if (z === 1) { x = 0; y = 0; }
      draw();
    };
    var show = function (i) {
      at = (i + pics.length) % pics.length;
      var im = pics[at], a = im.closest("a[href]");
      big.src = a && /\.(jpe?g|png|webp|svg)$/i.test(a.getAttribute("href")) ? a.href : (im.currentSrc || im.src);
      big.alt = im.alt;
      var fig = im.closest("figure"), fc = fig && fig.querySelector("figcaption");
      cap.textContent = fc ? fc.textContent : im.alt;
      z = 1; x = 0; y = 0; draw();
      box.querySelector(".lb-prev").hidden = box.querySelector(".lb-next").hidden = pics.length < 2;
    };
    var open = function (i) { back = document.activeElement; show(i); box.hidden = false; document.documentElement.classList.add("lb-open"); box.querySelector('[data-a="close"]').focus(); };
    var close = function () { box.hidden = true; document.documentElement.classList.remove("lb-open"); big.removeAttribute("src"); if (back) back.focus(); };
    pics.forEach(function (im, i) {
      im.classList.add("zoomable");
      if (!im.closest("a")) { im.tabIndex = 0; im.setAttribute("role", "button"); im.setAttribute("aria-label", L.view + ": " + im.alt); }
      var go = function (e) { e.preventDefault(); open(i); };
      (im.closest("a") || im).addEventListener("click", go);
      im.addEventListener("keydown", function (e) { if (e.key === "Enter" || e.key === " ") go(e); });
    });
    box.addEventListener("click", function (e) {
      var a = e.target.getAttribute("data-a");
      if (a === "close") close(); else if (a === "in") zoom(z * 1.5); else if (a === "out") zoom(z / 1.5);
      else if (a === "fit") zoom(1); else if (a === "prev") show(at - 1); else if (a === "next") show(at + 1);
      else if (e.target === stage && z === 1) close();
    });
    stage.addEventListener("wheel", function (e) { e.preventDefault(); zoom(z * (e.deltaY < 0 ? 1.25 : 0.8), e.clientX, e.clientY); }, { passive: false });
    big.addEventListener("dblclick", function (e) { zoom(z > 1 ? 1 : 2.5, e.clientX, e.clientY); });
    big.addEventListener("dragstart", function (e) { e.preventDefault(); });
    stage.addEventListener("pointerdown", function (e) { ptrs[e.pointerId] = e; last = e; stage.setPointerCapture(e.pointerId); pinch = 0; });
    stage.addEventListener("pointermove", function (e) {
      if (!ptrs[e.pointerId]) return;
      ptrs[e.pointerId] = e;
      var ids = Object.keys(ptrs);
      if (ids.length === 2) {
        var p = ptrs[ids[0]], q = ptrs[ids[1]], d = Math.hypot(p.clientX - q.clientX, p.clientY - q.clientY);
        if (pinch) zoom(z * d / pinch, (p.clientX + q.clientX) / 2, (p.clientY + q.clientY) / 2);
        pinch = d;
      } else if (z > 1 && last) { x += e.clientX - last.clientX; y += e.clientY - last.clientY; draw(); }
      last = e;
    });
    var up = function (e) { delete ptrs[e.pointerId]; pinch = 0; last = null; };
    stage.addEventListener("pointerup", up); stage.addEventListener("pointercancel", up);
    document.addEventListener("keydown", function (e) {
      if (box.hidden) return;
      if (e.key === "Escape") close(); else if (e.key === "ArrowLeft") show(at - 1); else if (e.key === "ArrowRight") show(at + 1);
      else if (e.key === "+" || e.key === "=") zoom(z * 1.5); else if (e.key === "-") zoom(z / 1.5); else if (e.key === "0") zoom(1);
      else if (e.key === "Tab") {   // keep focus inside the viewer
        var bs = Array.prototype.filter.call(box.querySelectorAll("button"), function (b) { return !b.hidden; });
        var i = bs.indexOf(document.activeElement);
        e.preventDefault(); bs[(i + (e.shiftKey ? -1 : 1) + bs.length) % bs.length].focus();
      }
    });
  }

  // Help page (help.html, D228): filter the articles as you type; open the ones that match.
  var find = document.getElementById("help-find");
  if (find) {
    var items = document.querySelectorAll(".help-item"), none = document.getElementById("help-none");
    find.addEventListener("input", function () {
      var q = find.value.trim().toLowerCase(), shown = 0;
      items.forEach(function (it) {
        var hit = !q || it.textContent.toLowerCase().indexOf(q) >= 0;
        it.hidden = !hit; it.open = !!q && hit; if (hit) shown++;
      });
      if (none) none.hidden = shown > 0;
    });
  }
})();
