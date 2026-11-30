// Skrip snapshot aksesibilitas & interaksi browser-agent (F1-F4). Disuntik lewat with_initialization_script.
// Ref, generasi snapshot, dan penanda elemen rahasia disimpan di closure (tidak bisa ditimpa halaman, T7).
(() => {
  if (window.__zsnap) return;
  const NAV_ID = Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 8);
  let gen = 0;
  let snapId = '';
  let snapOrigin = '';
  let refs = new Map(); // "e1" -> WeakRef(elemen)
  const secretEls = new WeakSet(); // elemen yang pernah diisi lewat placeholder rahasia {{nama}}
  let n = 0;

  const INTERACTIVE = 'a[href],button,input,select,textarea,summary,label,[role=button],[role=link],[role=checkbox],[role=radio],[role=textbox],[role=combobox],[role=menuitem],[role=tab],[role=switch],[contenteditable=""],[contenteditable=true],[tabindex]:not([tabindex="-1"])';
  const MAX_EXTRA_POINTER = 40;
  const SKIP_POINTER_TAGS = new Set(['HTML', 'BODY', 'HEAD', 'TITLE', 'SCRIPT', 'STYLE', 'META', 'LINK', 'NOSCRIPT', 'BR', 'HR', 'WBR', 'OPTION', 'OPTGROUP']);

  // allowZeroOpacity: true untuk elemen interaktif (pola custom checkbox/radio opacity:0 berukuran >0 di SPA seperti TodoMVC).
  const visible = (el, allowZeroOpacity = false) => {
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) return false;
    const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || cs.visibility === 'collapse' || cs.display === 'none') return false;
    if (!allowZeroOpacity && cs.opacity === '0') return false;
    return true;
  };

  const roleOf = (el) => {
    const r = el.getAttribute('role');
    if (r) return r;
    const t = el.tagName.toLowerCase();
    if (t === 'a') return 'link';
    if (t === 'label') return 'label';
    if (t === 'button' || t === 'summary') return 'button';
    if (t === 'select') return 'combobox';
    if (t === 'textarea') return 'textbox';
    if (t === 'input') {
      const ty = (el.getAttribute('type') || 'text').toLowerCase();
      return ({ checkbox: 'checkbox', radio: 'radio', submit: 'button', button: 'button', reset: 'button', range: 'slider' })[ty] || 'textbox';
    }
    return 'generic';
  };

  const labelledByText = (el) => {
    const ids = (el.getAttribute('aria-labelledby') || '').trim();
    if (!ids) return '';
    return ids.split(/\s+/).map((id) => {
      const target = document.getElementById(id);
      return target ? (target.innerText || target.textContent || '') : '';
    }).filter(Boolean).join(' ');
  };

  // Untuk custom checkbox/radio tanpa id/for (mis. TodoMVC React: <input class="toggle"><label>...</label>), ambil teks label sibling.
  const siblingLabelText = (el) => {
    if (el.tagName !== 'INPUT') return '';
    const ty = (el.type || '').toLowerCase();
    if (ty !== 'checkbox' && ty !== 'radio') return '';
    const next = el.nextElementSibling;
    if (next && next.tagName === 'LABEL' && (!next.htmlFor || next.htmlFor === el.id)) {
      return next.innerText || next.textContent || '';
    }
    const prev = el.previousElementSibling;
    if (prev && prev.tagName === 'LABEL' && (!prev.htmlFor || prev.htmlFor === el.id)) {
      return prev.innerText || prev.textContent || '';
    }
    return '';
  };

  const nameOf = (el) => {
    const label = el.labels && el.labels[0] ? (el.labels[0].innerText || el.labels[0].textContent || '') : '';
    const v = el.getAttribute('aria-label') || labelledByText(el) || label || siblingLabelText(el) ||
      el.getAttribute('placeholder') || el.getAttribute('title') || el.getAttribute('alt') ||
      (el.tagName === 'INPUT' && ['submit', 'button', 'reset'].includes((el.type || '').toLowerCase()) ? el.value : '') ||
      el.innerText || (el.tagName === 'LABEL' ? (el.textContent || '') : '');
    return String(v).replace(/"/g, "'").replace(/\s+/g, ' ').trim().slice(0, 80);
  };

  // Same-origin boleh path (+query/hash); beda origin WAJIB tampil origin + path penuh agar domain tidak tersembunyi.
  const formatLinkHref = (rawHref) => {
    if (!rawHref) return '';
    try {
      const u = new URL(rawHref, location.href);
      if (u.protocol === 'http:' || u.protocol === 'https:') {
        if (u.origin === location.origin) {
          return (u.pathname + u.search + u.hash).replace(/\s+/g, '').slice(0, 120);
        }
        return (u.origin + u.pathname + u.search + u.hash).replace(/\s+/g, '').slice(0, 180);
      }
      return String(u.href || rawHref).replace(/\s+/g, '').slice(0, 120);
    } catch (_) {
      return String(rawHref).replace(/\s+/g, '').slice(0, 120);
    }
  };

  const fieldHint = (el) => {
    const label = el.labels && el.labels[0] ? el.labels[0].innerText : '';
    return [
      el.getAttribute('autocomplete') || '',
      el.getAttribute('name') || '',
      el.id || '',
      el.getAttribute('placeholder') || '',
      el.getAttribute('aria-label') || '',
      label || '',
    ].join(' ').toLowerCase();
  };

  const isPassword = (el) => el.tagName === 'INPUT' && (el.type || '').toLowerCase() === 'password';

  const isCardOrOtpField = (el) => {
    if (!['INPUT', 'TEXTAREA'].includes(el.tagName)) return false;
    const ac = (el.getAttribute('autocomplete') || '').toLowerCase();
    if (/\b(one-time-code|cc-number|cc-csc|cc-exp|cc-exp-month|cc-exp-year|cc-name)\b/.test(ac)) return true;
    const h = fieldHint(el);
    return /\b(otp|cvv|cvc|ccv|ssn|card[-_\s]?number|credit[-_\s]?card|debit[-_\s]?card|nomor[-_\s]?kartu|kartu[-_\s]?kredit|kode[-_\s]?(otp|verifikasi|keamanan)|one[-_\s]?time[-_\s]?(code|password)|no[-_\s]?rek(ening)?|rekening|routing[-_\s]?number|iban|pin)\b/.test(h);
  };

  const isSensitiveField = (el) => {
    if (secretEls.has(el) || isPassword(el) || isCardOrOtpField(el)) return true;
    const ac = (el.getAttribute('autocomplete') || '').toLowerCase();
    if (/\b(current-password|new-password)\b/.test(ac)) return true;
    const h = fieldHint(el);
    return /\b(password|passwd|kata[-_\s]?sandi|sandi|passcode|secret[-_\s]?key|api[-_\s]?key)\b/.test(h);
  };

  const detectSensitivePage = () => {
    const reasons = [];
    for (const el of document.querySelectorAll('input,textarea')) {
      if (!visible(el, true)) continue;
      if (isCardOrOtpField(el)) {
        const ac = (el.getAttribute('autocomplete') || '').toLowerCase();
        const h = fieldHint(el);
        if (ac.includes('one-time-code') || /\b(otp|kode[-_\s]?(otp|verifikasi)|one[-_\s]?time)\b/.test(h)) {
          if (!reasons.includes('kolom OTP/verifikasi')) reasons.push('kolom OTP/verifikasi');
        } else if (ac.includes('cc-') || /\b(cvv|cvc|ccv|card|kartu)\b/.test(h)) {
          if (!reasons.includes('kolom kartu pembayaran')) reasons.push('kolom kartu pembayaran');
        } else {
          if (!reasons.includes('kolom finansial/sensitif')) reasons.push('kolom finansial/sensitif');
        }
      }
    }
    return { sensitive: reasons.length > 0, sensitiveReasons: reasons };
  };

  const formInfo = (el) => {
    const form = el.form || (el.closest ? el.closest('form') : null);
    const method = (el.getAttribute('formmethod') || (form && form.getAttribute('method')) || '').toLowerCase();
    const rawAction = el.getAttribute('formaction') || (form && form.getAttribute('action')) || '';
    let formAction = '';
    if (rawAction) {
      try { formAction = new URL(rawAction, location.href).href; } catch (_) { formAction = rawAction; }
    }
    return { formMethod: method, formAction };
  };

  const resolveRef = (id, expectedSnapId) => {
    if (expectedSnapId && expectedSnapId !== snapId) {
      return { error: 'ref basi, panggil snapshot ulang' };
    }
    if (snapOrigin && location.origin !== snapOrigin) {
      return { error: 'origin halaman berubah sejak snapshot dibuat, panggil snapshot ulang' };
    }
    const el = refs.get(id)?.deref();
    if (!el || !el.isConnected) {
      return { error: 'ref basi, panggil snapshot ulang' };
    }
    return { el };
  };

  const snap = (mode) => {
    const full = mode === 'full';
    const maxRefs = full ? 350 : 200;
    const maxText = full ? 5000 : 2000;
    refs = new Map();
    n = 0;
    snapId = NAV_ID + ':' + (++gen);
    snapOrigin = location.origin;
    const lines = [];
    const recorded = new Set();
    const ancestorsOfRecorded = new Set();
    const markRecorded = (el) => {
      recorded.add(el);
      let p = el.parentElement;
      while (p && !ancestorsOfRecorded.has(p)) {
        ancestorsOfRecorded.add(p);
        p = p.parentElement;
      }
    };
    const insideRecorded = (el) => {
      let cur = el;
      while (cur) {
        if (recorded.has(cur)) return true;
        cur = cur.parentElement;
      }
      return false;
    };
    const pushElem = (el, forcedRole) => {
      const id = 'e' + (++n);
      refs.set(id, new WeakRef(el));
      markRecorded(el);
      const role = forcedRole || roleOf(el);
      const sens = isSensitiveField(el);
      let line = `[${id}] ${role} "${nameOf(el)}"`;
      if (role === 'textbox' || role === 'combobox') {
        if (sens) {
          line += ' value=<disamarkan>';
        } else {
          const val = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.tagName === 'SELECT'
            ? String(el.value || '')
            : String(el.innerText || '');
          line += ` value="${val.replace(/\s+/g, ' ').slice(0, 60)}"`;
        }
      }
      if (el.tagName === 'SELECT' && el.options) {
        const opts = Array.from(el.options).slice(0, 12).map((o) => `${o.value}=${o.text.trim().slice(0, 30)}`);
        if (opts.length) line += ` options=[${opts.join(', ')}]`;
      }
      if (role === 'checkbox' || role === 'radio' || role === 'switch') {
        if (el.checked || el.getAttribute('aria-checked') === 'true') line += ' checked';
      }
      if (el.disabled || el.getAttribute('aria-disabled') === 'true') line += ' disabled';
      if (role === 'link') {
        const rawHref = el.href || el.getAttribute('href') || '';
        const target = formatLinkHref(rawHref);
        if (target) line += ' -> ' + target;
      }
      lines.push(line);
    };

    let truncated = false;
    for (const el of document.querySelectorAll(INTERACTIVE)) {
      if (el.tagName === 'INPUT' && (el.type || '').toLowerCase() === 'hidden') continue;
      const isLabel = el.tagName === 'LABEL';
      if (!visible(el, !isLabel)) continue;
      if (isLabel) {
        if (el.closest('button, a[href]')) continue;
        if (!nameOf(el)) continue;
      }
      pushElem(el, '');
      if (n >= maxRefs) { lines.push('... (dipotong)'); truncated = true; break; }
    }

    // Pass 2: elemen dengan cursor:pointer yang berada di luar elemen interaktif tercatat (maks MAX_EXTRA_POINTER).
    if (!truncated && n < maxRefs && document.body) {
      let extra = 0;
      for (const el of document.body.querySelectorAll('*')) {
        if (extra >= MAX_EXTRA_POINTER || n >= maxRefs) break;
        if (SKIP_POINTER_TAGS.has(el.tagName)) continue;
        if (recorded.has(el) || ancestorsOfRecorded.has(el) || insideRecorded(el)) continue;
        const hasLabelHint = Boolean(
          el.getAttribute('aria-label') ||
          el.getAttribute('title') ||
          (el.textContent && el.textContent.trim())
        );
        if (!hasLabelHint) continue;
        if (!visible(el, false)) continue;
        const cs = getComputedStyle(el);
        if (cs.cursor !== 'pointer') continue;
        const nm = nameOf(el);
        if (!nm) continue;
        const baseRole = roleOf(el);
        pushElem(el, baseRole === 'generic' ? 'clickable' : baseRole);
        extra++;
        if (n >= maxRefs) { lines.push('... (dipotong)'); break; }
      }
    }

    const text = (document.body ? document.body.innerText : '').replace(/\s+/g, ' ').trim().slice(0, maxText);
    const { sensitive, sensitiveReasons } = detectSensitivePage();
    return JSON.stringify({
      snapId,
      origin: snapOrigin,
      url: location.href,
      title: document.title,
      refs: n,
      tree: lines.join('\n'),
      text,
      sensitive,
      sensitiveReasons,
    });
  };

  const rect = (id, expectedSnapId) => {
    const r0 = resolveRef(id, expectedSnapId);
    if (r0.error) return JSON.stringify({ error: r0.error });
    const el = r0.el;
    try { el.scrollIntoView({ block: 'center', inline: 'center', behavior: 'instant' }); } catch (_) { el.scrollIntoView({ block: 'center', inline: 'center' }); }
    const r = el.getBoundingClientRect();
    const x = r.left + r.width / 2;
    const y = r.top + r.height / 2;
    const inView = r.width >= 1 && r.height >= 1 && x >= 0 && y >= 0 && x <= window.innerWidth && y <= window.innerHeight;
    const top = inView ? document.elementFromPoint(x, y) : null;
    const topLabel = top && top.closest ? top.closest('label') : null;
    const labelByAssoc = Boolean(
      topLabel && (
        topLabel.control === el ||
        topLabel.contains(el) ||
        (el.id && topLabel.getAttribute('for') === el.id)
      )
    );
    const labelHit = Boolean(
      (el.labels && Array.from(el.labels).some((l) => l === top || l.contains(top))) ||
      labelByAssoc
    );
    const hit = Boolean(inView && top && (top === el || el.contains(top) || labelHit));
    const covered = hit ? '' : (top ? (top.tagName + (top.id ? '#' + top.id : '')) : 'di luar layar');
    const fi = formInfo(el);
    return JSON.stringify({
      x, y,
      left: r.left, top: r.top, width: r.width, height: r.height,
      scrollX: window.scrollX || 0, scrollY: window.scrollY || 0,
      viewportW: window.innerWidth || 0, viewportH: window.innerHeight || 0,
      dpr: window.devicePixelRatio || 1,
      hit, covered,
      tag: el.tagName.toLowerCase(),
      role: roleOf(el),
      name: nameOf(el),
      inputType: el.tagName === 'INPUT' ? (el.type || 'text').toLowerCase() : '',
      sensitive: isSensitiveField(el),
      password: isPassword(el),
      href: el.href || '',
      formMethod: fi.formMethod,
      formAction: fi.formAction,
      origin: location.origin,
      disabled: Boolean(el.disabled || el.getAttribute('aria-disabled') === 'true'),
    });
  };

  const focus = (id, expectedSnapId, clear) => {
    const r0 = resolveRef(id, expectedSnapId);
    if (r0.error) return JSON.stringify({ error: r0.error });
    const el = r0.el;
    el.focus();
    if (clear) {
      if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') {
        const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
        const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
        if (setter) setter.call(el, ''); else el.value = '';
        el.dispatchEvent(new Event('input', { bubbles: true }));
      } else if (el.isContentEditable) {
        el.textContent = '';
        el.dispatchEvent(new Event('input', { bubbles: true }));
      }
    }
    return JSON.stringify({ ok: true });
  };

  const markSecret = (id, expectedSnapId) => {
    const r0 = resolveRef(id, expectedSnapId);
    if (r0.error) return JSON.stringify({ error: r0.error });
    secretEls.add(r0.el);
    return JSON.stringify({ ok: true });
  };

  const selectOption = (id, expectedSnapId, value, label) => {
    const r0 = resolveRef(id, expectedSnapId);
    if (r0.error) return JSON.stringify({ error: r0.error });
    const el = r0.el;
    if (el.tagName !== 'SELECT') return JSON.stringify({ error: 'elemen bukan <select>' });
    const opts = Array.from(el.options);
    let pick = null;
    if (value !== null && value !== undefined && value !== '') {
      pick = opts.find((o) => o.value === value) || opts.find((o) => o.value.toLowerCase() === String(value).toLowerCase());
    }
    if (!pick && label !== null && label !== undefined && label !== '') {
      const want = String(label).trim().toLowerCase();
      pick = opts.find((o) => o.text.trim() === label) || opts.find((o) => o.text.trim().toLowerCase() === want);
    }
    if (!pick) return JSON.stringify({ error: 'opsi tidak ditemukan pada elemen select' });
    el.focus();
    el.value = pick.value;
    pick.selected = true;
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
    return JSON.stringify({ ok: true, value: pick.value, label: pick.text.trim() });
  };

  const scroll = (id, expectedSnapId, dx, dy) => {
    if (id) {
      const r0 = resolveRef(id, expectedSnapId);
      if (r0.error) return JSON.stringify({ error: r0.error });
      const el = r0.el;
      try { el.scrollIntoView({ block: 'center', inline: 'center', behavior: 'instant' }); } catch (_) { el.scrollIntoView(); }
      if (dx || dy) el.scrollBy(dx || 0, dy || 0);
      return JSON.stringify({ ok: true, scrollX: el.scrollLeft || 0, scrollY: el.scrollTop || 0 });
    }
    window.scrollBy(dx || 0, dy || 0);
    return JSON.stringify({ ok: true, scrollX: window.scrollX || 0, scrollY: window.scrollY || 0 });
  };

  // Cadangan DOM sintetis (hanya dipanggil bila CDP gagal; isTrusted=false).
  const domFallback = (op, id, expectedSnapId, arg) => {
    if (op === 'key') {
      const target = document.activeElement || document.body;
      if (!target) return JSON.stringify({ error: 'tidak ada elemen aktif' });
      const k = String(arg || '');
      target.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }));
      target.dispatchEvent(new KeyboardEvent('keyup', { key: k, bubbles: true, cancelable: true }));
      if (k === 'Enter' && target.form && typeof target.form.requestSubmit === 'function') {
        try { target.form.requestSubmit(); } catch (_) {}
      }
      return JSON.stringify({ ok: true });
    }
    const r0 = resolveRef(id, expectedSnapId);
    if (r0.error) return JSON.stringify({ error: r0.error });
    const el = r0.el;
    if (op === 'click' || op === 'dblclick') {
      el.focus();
      el.click();
      if (op === 'dblclick') el.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
      return JSON.stringify({ ok: true });
    }
    if (op === 'hover') {
      el.dispatchEvent(new MouseEvent('mouseenter', { bubbles: false }));
      el.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));
      return JSON.stringify({ ok: true });
    }
    if (op === 'type') {
      el.focus();
      const text = String(arg || '');
      if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') {
        const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
        const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
        const next = (el.value || '') + text;
        if (setter) setter.call(el, next); else el.value = next;
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
      } else if (el.isContentEditable) {
        el.textContent = (el.textContent || '') + text;
        el.dispatchEvent(new Event('input', { bubbles: true }));
      }
      return JSON.stringify({ ok: true });
    }
    return JSON.stringify({ error: 'operasi cadangan tidak dikenal' });
  };

  const pageText = () => (document.body ? document.body.innerText : '');
  const checkSensitive = () => JSON.stringify({ url: location.href, title: document.title, ...detectSensitivePage() });

  const api = Object.freeze({
    snap,
    rect,
    focus,
    markSecret,
    selectOption,
    scroll,
    domFallback,
    pageText,
    checkSensitive,
  });
  Object.defineProperty(window, '__zsnap', { value: api.snap, writable: false, configurable: false });
  Object.defineProperty(window, '__zrect', { value: api.rect, writable: false, configurable: false });
  Object.defineProperty(window, '__zfocus', { value: api.focus, writable: false, configurable: false });
  Object.defineProperty(window, '__zagent', { value: api, writable: false, configurable: false });
})();
