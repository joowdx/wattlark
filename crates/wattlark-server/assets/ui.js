// wattlark owner screens. Pages work without this file; it only adds:
// - a submit lock with a busy label (FR-022, T014a);
// - a confirm step for buttons marked `data-confirm`, and before moving a plug between machines;
// - live values on the status page (research R5, T030);
// - the browser's time zone preselected on the add-shop form.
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

  // A plug held by another machine moves only after the owner confirms it (R11); the server
  // then takes it off the other machine first.
  function confirmMove(form) {
    var sel = form.querySelector("select[name=device_id]");
    var move = form.querySelector("input[name=move]");
    var opt = sel && sel.options[sel.selectedIndex];
    if (!opt || !move) return true;
    move.value = "0";
    var holder = opt.dataset.holderId;
    if (!holder || holder === form.dataset.machineId) return true;
    var ask = "Move plug " + opt.dataset.mac + " from " + opt.dataset.holder + " to " +
      form.dataset.machineName + "?";
    if (!window.confirm(ask)) return false;
    move.value = "1";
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
    if (form.classList.contains("assign") && !confirmMove(form)) {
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

  // ---- Status page: live values over the shop's event stream ----

  function two(n) {
    return (n < 10 ? "0" : "") + n;
  }

  function ageText(ms) {
    var s = Math.max(0, Math.floor(ms / 1000));
    if (s < 60) {
      return s + " s ago";
    }
    if (s < 3600) {
      return Math.floor(s / 60) + " min ago";
    }
    return Math.floor(s / 3600) + " h ago";
  }

  // `2026-11-27 14:03:05 PST`, like the server's times.
  function timeText(ms, zone) {
    try {
      var parts = {};
      new Intl.DateTimeFormat("en-US", {
        timeZone: zone || undefined,
        year: "numeric",
        month: "2-digit",
        day: "2-digit",
        hour: "2-digit",
        minute: "2-digit",
        second: "2-digit",
        hourCycle: "h23",
        timeZoneName: "short"
      })
        .formatToParts(new Date(ms))
        .forEach(function (p) {
          parts[p.type] = p.value;
        });
      return parts.year + "-" + parts.month + "-" + parts.day + " " + parts.hour + ":" +
        parts.minute + ":" + parts.second + " " + parts.timeZoneName;
    } catch (e) {
      var d = new Date(ms);
      return d.getFullYear() + "-" + two(d.getMonth() + 1) + "-" + two(d.getDate()) + " " +
        two(d.getHours()) + ":" + two(d.getMinutes()) + ":" + two(d.getSeconds());
    }
  }

  function setText(row, sel, text) {
    var cell = row.querySelector(sel);
    if (cell && cell.textContent !== text) {
      cell.textContent = text;
    }
  }

  function live() {
    var root = document.getElementById("live");
    if (!root || !root.dataset.live || !window.EventSource) {
      return;
    }
    var main = document.querySelector("main");
    var shop = main ? main.dataset.shop : "";
    var zone = main ? main.dataset.zone : "";
    var offset = Number(root.dataset.now) - Date.now();
    var threshold = Number(root.dataset.thresholdMs) || 10000;
    var conn = document.getElementById("conn");
    var labels = { states: {}, causes: {} };
    try {
      labels = JSON.parse(document.getElementById("labels").textContent);
    } catch (e) {
      // Codes stay readable without the label table.
    }

    function rows(device) {
      return root.querySelectorAll('tr[data-device="' + device + '"]');
    }

    // Ages tick against server time; a value older than the gap threshold is never shown as live.
    function tick() {
      var now = Date.now() + offset;
      root.querySelectorAll("tr[data-device]").forEach(function (row) {
        var ts = Number(row.dataset.ts);
        if (!ts) {
          return;
        }
        setText(row, ".age", ageText(now - ts));
        row.classList.toggle("stale", now - ts > threshold);
      });
    }

    function onReading(ev) {
      var d = JSON.parse(ev.data);
      rows(d.device_id).forEach(function (row) {
        row.dataset.ts = d.ts_ms;
        setText(row, ".power", d.power_w.toFixed(1) + " W");
        setText(row, ".voltage", d.voltage_v == null ? "" : d.voltage_v.toFixed(1) + " V");
        setText(row, ".current", d.current_a == null ? "" : d.current_a.toFixed(2) + " A");
        setText(row, ".relay", d.relay_on ? "On" : "Off");
      });
      tick();
    }

    function onState(ev) {
      var d = JSON.parse(ev.data);
      rows(d.device_id).forEach(function (row) {
        if (row.dataset.state === d.state && row.dataset.since === String(d.since_ms)) {
          return;
        }
        row.dataset.state = d.state;
        row.dataset.since = d.since_ms;
        var badge = row.querySelector(".state .badge");
        if (badge) {
          badge.className = "badge " + d.state;
          badge.textContent = labels.states[d.state] || d.state;
        }
        setText(row, ".state .cause", d.gap_cause ? labels.causes[d.gap_cause] || d.gap_cause : "");
        setText(row, ".state .since", "since " + timeText(d.since_ms, zone));
        var hint = row.querySelector(".state .scan-ip");
        var wanted = d.state === "gap" && d.gap_cause === "plug_unreachable";
        if (wanted && !hint) {
          hint = document.createElement("a");
          hint.className = "scan-ip";
          hint.href = "/shops/" + shop + "/plugs#scan";
          hint.textContent = "Scan its IP";
          row.querySelector(".state").append(" ", hint);
        } else if (!wanted && hint) {
          hint.remove();
        }
      });
    }

    // The browser retries a dropped stream by itself; one it gave up on is reopened here. Every
    // (re)connect starts with each plug's current state, so the page catches up.
    function connect() {
      var es = new EventSource(root.dataset.live);
      es.addEventListener("open", function () {
        if (conn) {
          conn.hidden = true;
        }
      });
      es.addEventListener("error", function () {
        if (conn) {
          conn.hidden = false;
        }
        if (es.readyState === EventSource.CLOSED) {
          setTimeout(connect, 3000);
        }
      });
      es.addEventListener("reading", onReading);
      es.addEventListener("state", onState);
    }

    connect();
    tick();
    setInterval(tick, 1000);
  }

  // The add-shop form starts on the browser's own time zone when it is in the list.
  function zoneDefault() {
    var sel = document.querySelector("select[name=time_zone]");
    if (!sel || sel.value || !window.Intl) {
      return;
    }
    var mine = Intl.DateTimeFormat().resolvedOptions().timeZone;
    if (mine && sel.querySelector('option[value="' + mine + '"]')) {
      sel.value = mine;
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", function () {
      live();
      zoneDefault();
    });
  } else {
    live();
    zoneDefault();
  }
})();
