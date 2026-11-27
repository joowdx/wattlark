// wattlark owner screens. Pages work without this file; it only adds:
// - a submit lock with a busy label (FR-022, T014a);
// - a confirm step for buttons marked `data-confirm`.
"use strict";

(function () {
  function lock(form, submitter) {
    if (form.dataset.pending === "1") {
      return false;
    }
    form.dataset.pending = "1";
    var buttons = form.querySelectorAll("button[type=submit], button:not([type])");
    buttons.forEach(function (b) {
      b.setAttribute("aria-busy", "true");
      // Disable on the next tick so the clicked button's name/value is still submitted.
      setTimeout(function () {
        b.disabled = true;
      }, 0);
    });
    var b = submitter || buttons[0];
    if (b) {
      b.dataset.label = b.textContent;
      b.textContent = b.dataset.busy || "Working…";
    }
    return true;
  }

  document.addEventListener("submit", function (ev) {
    var form = ev.target;
    var submitter = ev.submitter || null;
    var ask = (submitter && submitter.dataset.confirm) || form.dataset.confirm;
    if (ask && !window.confirm(ask)) {
      ev.preventDefault();
      return;
    }
    if (!lock(form, submitter)) {
      ev.preventDefault();
    }
  });

  // Coming back with the browser's back button restores a page from cache with its buttons
  // still locked; unlock them.
  window.addEventListener("pageshow", function (ev) {
    if (!ev.persisted) {
      return;
    }
    document.querySelectorAll("form[data-pending='1']").forEach(function (form) {
      delete form.dataset.pending;
      form.querySelectorAll("button").forEach(function (b) {
        b.disabled = false;
        b.removeAttribute("aria-busy");
        if (b.dataset.label) {
          b.textContent = b.dataset.label;
        }
      });
    });
  });
})();
