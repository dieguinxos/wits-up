// Librería común de interfaz de Blast.
//
//   <link rel="stylesheet" href="https://cfx-nui-blast_ui/web/blast-ui.css">
//   <script src="https://cfx-nui-blast_ui/web/blast-ui.js"></script>
//
// Entradas y salidas: Blast.show(el) y Blast.hide(el). El movimiento sale de
// data-motion (fade, rise, drop, scale, left, right, collapse, wipe).
// Se puede interrumpir: si sale a mitad de entrar, vuelve por donde venía.
// Los comportamientos (desplegables, pestañas, +/-...) van delegados en el
// documento, así que también funcionan con HTML creado después.
(() => {
  if (window.Blast) return;

  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const duration = 240;
  const exitSpeed = 1.25; // La salida es un poco más rápida que la entrada.
  const easing = 'cubic-bezier(.4, 0, .2, 1)';
  const states = new WeakMap();

  const shift = (transform) => () => [{ opacity: 0, transform }, { opacity: 1, transform: 'none' }];
  const motions = {
    fade: () => [{ opacity: 0 }, { opacity: 1 }],
    rise: shift('translateY(10px)'),
    drop: shift('translateY(-8px)'),
    scale: shift('scale(.97)'),
    left: shift('translateX(-18px)'),
    right: shift('translateX(18px)'),
    wipe: () => [{ clipPath: 'inset(0 100% 0 0)' }, { clipPath: 'inset(0 0 0 0)' }],
    collapse: (el) => {
      const style = getComputedStyle(el);
      const closed = { opacity: 0, height: '0px', minHeight: '0px', overflow: 'hidden' };
      const open = { opacity: 1, height: `${el.offsetHeight}px`, minHeight: '0px', overflow: 'hidden' };
      for (const name of ['paddingTop', 'paddingBottom', 'marginTop', 'marginBottom']) {
        closed[name] = '0px';
        open[name] = style[name];
      }
      return [closed, open];
    },
  };

  // Una sola animación por elemento: entrar es reproducirla y salir, rebobinarla.
  function move(el, visible) {
    const state = states.get(el) ?? { visible: !el.hidden };
    states.set(el, state);
    if (state.visible === visible) return state.done ?? Promise.resolve();
    state.visible = visible;

    if (visible) el.hidden = false;
    el.inert = !visible; // Lo que está saliendo ya no se puede pulsar.
    const settle = () => {
      state.animation = null;
      el.hidden = !state.visible;
      el.inert = false;
    };

    if (reduced.matches) {
      clearTimeout(state.guard);
      state.animation?.cancel();
      settle();
      state.resolve?.();
      return (state.done = Promise.resolve());
    }
    if (!state.animation) {
      const frames = (motions[el.dataset.motion] ?? motions.rise)(el);
      const animation = el.animate(frames, { duration, easing, fill: 'both' });
      if (!visible) animation.currentTime = duration;
      state.animation = animation;
      // Si la interrumpen, la promesa acaba cuando de verdad se queda quieta.
      state.done = new Promise((resolve) => { state.resolve = resolve; });
      animation.onfinish = () => {
        clearTimeout(state.guard);
        settle();
        animation.cancel();
        state.resolve();
      };
    }
    state.animation.playbackRate = visible ? 1 : -exitSpeed;
    state.animation.play();
    // Con la interfaz oculta el navegador no pinta y la animación no acabaría nunca.
    clearTimeout(state.guard);
    const { animation } = state;
    state.guard = setTimeout(() => animation.finish(), duration + 200);
    return state.done;
  }

  const show = (el) => move(el, true);
  const hide = (el) => move(el, false);
  /** Coloca el estado final sin animar. */
  function jump(el, visible) {
    const state = states.get(el);
    clearTimeout(state?.guard);
    state?.animation?.cancel();
    state?.resolve?.();
    states.set(el, { visible });
    el.hidden = !visible;
    el.inert = false;
  }
  const isShown = (el) => states.get(el)?.visible ?? !el.hidden;
  const toggle = (el, visible = !isShown(el)) => move(el, visible);

  /** Entra un elemento recién creado dentro de `parent`. */
  function add(parent, el) {
    el.hidden = true;
    parent.append(el);
    return show(el);
  }
  const remove = (el) => hide(el).then(() => { if (!isShown(el)) el.remove(); });

  const create = (tag, className, text) => {
    const el = document.createElement(tag);
    if (className) el.className = className;
    if (text !== undefined && text !== null) el.textContent = text;
    return el;
  };
  const emit = (el, name, detail) => el.dispatchEvent(new CustomEvent(name, { bubbles: true, detail }));

  // ── Iconos ────────────────────────────────────────────────────────────────
  // <b-icon name="check"></b-icon>. Van dentro para no depender de internet.
  const paths = {
    arrow: 'M5 12h14M13 6l6 6-6 6', back: 'M19 12H5M11 6l-6 6 6 6', bag: 'M5 8h14l1 13H4ZM8.500 8V6.500a3.500 3.500 0 0 1 7 0V8',
    ban: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM5.700 5.700l12.600 12.600', bank: 'M3 9.500 12 4l9 5.500ZM5.500 10v8M10 10v8M14 10v8M18.500 10v8M3 20h18',
    bell: 'M6 16.500V11a6 6 0 0 1 12 0v5.500l1.500 1.500h-15ZM10 21h4', bolt: 'M13 3 5 13.500h6L10 21l9-11h-6.500Z', broom: 'M12 3v8M8.500 11h7L18.500 20.500h-13ZM10 16.500v4M14 16.500v4', box: 'M4 7.500 12 3l8 4.500v9L12 21l-8-4.500ZM4 7.500l8 4.500 8-4.500M12 12v9',
    camera: 'M4 7.500h4L9.500 5h5L16 7.500h4V19H4ZM12 16a3 3 0 1 0 0-6 3 3 0 0 0 0 6', car: 'M4 16v-4l2-5.500h12l2 5.500v4ZM4 12h16M6.500 16v2.500M17.500 16v2.500M7.500 14h.01M16.500 14h.01',
    cart: 'M3 4h2.500l2 11h10.500l2-8H6.500M9 20h.01M17 20h.01', chart: 'M4 20V4M4 20h16M8.500 16v-4M13 16V8M17.500 16v-6', chat: 'M4 5h16v11.500H10L5.500 20v-3.500H4Z', check: 'M5 12.500 10 17.500 19.500 7',
    clock: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 7v5l3.500 2', close: 'M6 6l12 12M18 6 6 18', crown: 'M4 18h16l1-11-5 4-4-6-4 6-5-4Z', cube: 'M12 3 4 7.500v9L12 21l8-4.500v-9ZM12 12l8-4.500M12 12v9M12 12 4 7.500',
    down: 'M6 9l6 6 6-6', edit: 'M4 20h4L19 9l-4-4L4 16ZM13 7l4 4', eye: 'M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12ZM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6', flag: 'M5 21V4h13l-2.500 4.500L18 13H5',
    gear: 'M12 15.500a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7ZM12 3v3M12 18v3M3 12h3M18 12h3M5.600 5.600l2.200 2.200M16.200 16.200l2.200 2.200M18.400 5.600l-2.200 2.200M7.800 16.200l-2.200 2.200', gun: 'M3 7h18v4h-9l-1 3H8l-1.500 5H3l1.500-8H3Z',
    heart: 'M12 20S4 15 4 9.200A4.200 4.200 0 0 1 12 7.500a4.200 4.200 0 0 1 8 1.700C20 15 12 20 12 20Z', home: 'M4 11l8-7 8 7v9h-5.500v-6h-5v6H4Z', id: 'M3 5h18v14H3ZM8.500 12a2 2 0 1 0 0-4 2 2 0 0 0 0 4ZM5.500 16c.6-1.600 1.700-2.200 3-2.200s2.400.6 3 2.200M14.500 9.500H18M14.500 13.500H18',
    image: 'M4 5h16v14H4ZM4 16l4.500-4.500 3.500 3.500 3-3 5 5M14.500 9h.01', info: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 11v5.500M12 7.500h.01', key: 'M8 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8ZM12 12h9v3.500M17 12v3', lock: 'M5.500 11h13v9.500h-13ZM8.500 11V8a3.500 3.500 0 0 1 7 0v3',
    map: 'M3.500 6.500 9 4l6 2.500L20.500 4v13.500L15 20l-6-2.500L3.500 20ZM9 4v13.500M15 6.500V20', medkit: 'M4 8h16v11.500H4ZM9 8V5h6v3M12 11v5.500M9.200 13.700h5.600', mic: 'M12 14.500a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v5.500a3 3 0 0 0 3 3ZM6 11.500a6 6 0 0 0 12 0M12 17.500V21',
    minus: 'M5 12h14', money: 'M3 6.500h18v11H3ZM12 14.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5ZM6 12h.01M18 12h.01', more: 'M5.500 12h.01M12 12h.01M18.500 12h.01', music: 'M9 18V6l11-2v12M9 18a2.500 2.500 0 1 1-5 0 2.500 2.500 0 0 1 5 0ZM20 16a2.500 2.500 0 1 1-5 0 2.500 2.500 0 0 1 5 0Z',
    next: 'M6 5l9 7-9 7ZM18.500 5v14', pause: 'M8.500 5v14M15.500 5v14', phone: 'M7 3h10v18H7ZM11 18h2', pin: 'M12 21s-6.500-6-6.500-11a6.500 6.500 0 0 1 13 0c0 5-6.500 11-6.500 11ZM12 12.200a2.200 2.200 0 1 0 0-4.400 2.200 2.200 0 0 0 0 4.400', play: 'M7 4.500l12 7.500-12 7.500Z', plus: 'M12 5v14M5 12h14',
    prev: 'M18 5l-9 7 9 7ZM5.500 5v14', refresh: 'M20 12a8 8 0 1 1-2.500-5.800M20 4v4.500h-4.500', search: 'M10.800 17.300a6.500 6.500 0 1 0 0-13 6.500 6.500 0 0 0 0 13ZM15.600 15.600 20.500 20.500', send: 'M4 12 20.500 4 16 20.500l-4-6.500Z', shield: 'M12 3l7.500 3v5.500c0 5-3.200 8-7.500 9.500-4.300-1.500-7.500-4.500-7.500-9.500V6Z',
    shirt: 'M8.500 4 3.500 7l2 4 2-1v10h9V10l2 1 2-4-5-3a3.500 3.500 0 0 1-7 0Z', skull: 'M12 3a8 8 0 0 0-8 8c0 3 1.500 4.500 3 5.500V20h10v-3.500c1.500-1 3-2.500 3-5.500a8 8 0 0 0-8-8ZM9 12h.01M15 12h.01M10.500 20v-2.500M13.500 20v-2.500', spray: 'M7 21V11.500c0-1.500 1-2.500 2.500-2.500h3c1.500 0 2.500 1 2.500 2.500V21ZM9 9V6h4v3M7 14.500h8M16.500 5.500h.01M19 4h.01M19 7h.01', star: 'M12 3.500l2.600 5.400 5.900.8-4.300 4.100 1 5.900-5.200-2.800-5.200 2.800 1-5.900L3.500 9.700l5.900-.8Z',
    tool: 'M14.500 9.500 5 19M20 7.500A4.500 4.500 0 0 1 14 12l-2-2a4.500 4.500 0 0 1 4.500-6L14 6.500 17.500 10Z', trash: 'M4.500 7h15M9 7V4h6v3M6.500 7l1 13.500h9l1-13.500M10 11v6M14 11v6', trophy: 'M7.500 4h9v6a4.500 4.500 0 0 1-9 0ZM7.500 5.500H4c0 3 1 5 3.800 5M16.500 5.500H20c0 3-1 5-3.800 5M12 14.500V18M8 20.500h8',
    unlock: 'M5.500 11h13v9.500h-13ZM8.500 11V8a3.500 3.500 0 0 1 6.700-1.500', up: 'M6 15l6-6 6 6', upload: 'M12 16V4.500M7 9l5-5 5 5M4.500 15.500v5h15v-5', user: 'M12 11.500a4 4 0 1 0 0-8 4 4 0 0 0 0 8ZM4 20.500c.5-4 3.500-6 8-6s7.500 2 8 6', users: 'M9 11.500A3.500 3.500 0 1 0 9 4.500a3.500 3.500 0 0 0 0 7ZM2.500 20c.4-3.500 2.800-5.500 6.500-5.500s6.100 2 6.500 5.500M16 5a3.300 3.300 0 0 1 0 6.300M18 14.800c2.100.7 3.300 2.500 3.500 5.200',
    volume: 'M4 9.500v5h3.500L12 18.500v-13L7.500 9.500ZM15.500 9a4.500 4.500 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11', warning: 'M12 4 2.500 20h19ZM12 10v4.500M12 17.200h.01',
  };
  customElements.define('b-icon', class extends HTMLElement {
    static observedAttributes = ['name'];
    attributeChangedCallback() {
      const path = paths[this.getAttribute('name')] ?? paths.info;
      this.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${path}"/></svg>`;
    }
  });
  const icon = (name) => {
    const el = document.createElement('b-icon');
    el.setAttribute('name', name);
    return el;
  };

  // ── Menús que cuelgan de un botón ─────────────────────────────────────────
  // <div class="b-drop"><button data-drop>…</button><div class="b-menu" hidden>…</div></div>
  const openDrops = new Set();
  const dropParts = (root) => ({ trigger: root.querySelector('[data-drop]'), menu: root.querySelector(':scope > .b-menu, :scope > .b-popover') });
  function toggleDrop(root, open) {
    const { trigger, menu } = dropParts(root);
    if (!menu || isShown(menu) === open) return;
    if (open) {
      for (const other of openDrops) if (!other.contains(root)) toggleDrop(other, false);
      openDrops.add(root);
    } else openDrops.delete(root);
    trigger.setAttribute('aria-expanded', open);
    menu.dataset.motion ||= 'drop';
    void toggle(menu, open);
    if (open) {
      // Si no cabe debajo, abre hacia arriba.
      const below = innerHeight - trigger.getBoundingClientRect().bottom;
      root.classList.toggle('is-up', below < menu.offsetHeight + 12 && trigger.getBoundingClientRect().top > below);
      if (root.closest('.b-dialog')) floatDrop(root, trigger, menu);
      (menu.querySelector('input') ?? menu.querySelector('[aria-selected="true"]') ?? menu.querySelector('button'))?.focus({ preventScroll: true });
    }
  }
  /** Dentro de una ventana el menú flota por encima: si no, su borde lo cortaría. */
  function floatDrop(root, trigger, menu) {
    const box = trigger.getBoundingClientRect(), up = root.classList.contains('is-up');
    Object.assign(menu.style, {
      position: 'fixed', right: 'auto', minWidth: `${box.width}px`,
      left: `${Math.max(8, Math.min(box.left, innerWidth - Math.max(menu.offsetWidth, box.width) - 8))}px`,
      top: up ? 'auto' : `${box.bottom + 6}px`, bottom: up ? `${innerHeight - box.top + 6}px` : 'auto',
    });
  }
  // Al mover lo de debajo ya no estaría en su sitio: se cierra.
  const leaveDrops = ({ target }) => {
    for (const root of [...openDrops]) if (root.closest('.b-dialog') && !(target instanceof Element && dropParts(root).menu.contains(target))) toggleDrop(root, false);
  };
  document.addEventListener('scroll', leaveDrops, true);
  addEventListener('resize', leaveDrops);
  function pickOption(root, option) {
    const { trigger } = dropParts(root);
    root.querySelectorAll('[role="option"]').forEach((item) => item.setAttribute('aria-selected', item === option));
    const label = trigger.querySelector('[data-label]');
    if (label) label.textContent = option.dataset.label ?? option.textContent.trim();
    root.dataset.value = option.dataset.value ?? option.textContent.trim();
    toggleDrop(root, false);
    trigger.focus({ preventScroll: true });
    emit(root, 'b-change', root.dataset.value);
  }

  // ── Pestañas ──────────────────────────────────────────────────────────────
  // La pastilla se desliza; los paneles (dentro de .b-panels) se funden en el sitio.
  function placeMarker(tabs) {
    const active = tabs.querySelector('[aria-selected="true"]');
    if (!active || !active.offsetWidth) return;
    for (const [name, value] of [['x', active.offsetLeft], ['y', active.offsetTop], ['w', active.offsetWidth], ['h', active.offsetHeight]])
      tabs.style.setProperty(`--${name}`, `${value}px`);
    // La primera vez aparece colocada, sin venir volando desde la esquina.
    requestAnimationFrame(() => tabs.classList.add('is-placed'));
  }
  function pickTab(tab) {
    const tabs = tab.closest('.b-tabs');
    if (tab.getAttribute('aria-selected') === 'true') return;
    tabs.querySelectorAll('[role="tab"]').forEach((item) => {
      item.setAttribute('aria-selected', item === tab);
      item.tabIndex = item === tab ? 0 : -1;
      const panel = document.getElementById(item.getAttribute('aria-controls'));
      if (!panel) return;
      panel.dataset.motion = 'fade';
      void toggle(panel, item === tab);
    });
    placeMarker(tabs);
    emit(tabs, 'b-change', tab.dataset.value ?? tab.textContent.trim());
  }
  const markerSizes = new ResizeObserver((entries) => entries.forEach(({ target }) => placeMarker(target)));
  // Si la página cambia la elegida por su cuenta, la pastilla también va.
  const markerPicks = new MutationObserver((changes) => new Set(changes.map(({ target }) => target.closest('.b-tabs'))).forEach((tabs) => tabs && placeMarker(tabs)));
  const watchTabs = (root) => root.querySelectorAll?.('.b-tabs').forEach((tabs) => {
    markerSizes.observe(tabs);
    markerPicks.observe(tabs, { subtree: true, childList: true, attributeFilter: ['aria-selected'] });
  });

  // ── Ventanas ──────────────────────────────────────────────────────────────
  // <div class="b-layer" hidden><section class="b-dialog" role="dialog">…
  const layers = [];
  const focusable = 'button:not([disabled]),input:not([disabled]),textarea:not([disabled]),[tabindex="0"]';
  function openLayer(layer) {
    if (isShown(layer)) return Promise.resolve();
    layer.returnFocus = document.activeElement;
    layers.push(layer);
    layer.dataset.motion = 'fade';
    const dialog = layer.querySelector('[role="dialog"]');
    const done = show(layer);
    if (dialog) {
      dialog.dataset.motion ||= 'scale';
      if (!states.has(dialog)) dialog.hidden = true;
      void show(dialog);
      dialog.tabIndex = -1;
      if (!layer.closest('[data-quiet]')) (dialog.querySelector('[autofocus]') ?? dialog).focus({ preventScroll: true });
    }
    return done;
  }
  function closeLayer(layer, result) {
    const index = layers.indexOf(layer);
    if (index >= 0) layers.splice(index, 1);
    if (!isShown(layer)) return Promise.resolve();
    const dialog = layer.querySelector('[role="dialog"]');
    if (dialog) void hide(dialog);
    if (layer.contains(document.activeElement)) layer.returnFocus?.focus?.({ preventScroll: true });
    emit(layer, 'b-close', result);
    return hide(layer);
  }
  /** Pregunta y espera: `if (await Blast.confirm({ title, text, danger: true })) …` */
  function confirm({ title, text = '', accept = 'Confirmar', cancel = 'Cancelar', danger = false, parent = document.body }) {
    return new Promise((resolve) => {
      const layer = create('div', 'b-layer');
      const dialog = create('section', 'b-dialog');
      dialog.setAttribute('role', 'dialog');
      dialog.setAttribute('aria-modal', 'true');
      dialog.setAttribute('aria-label', title);
      const actions = create('footer', 'b-dialog-actions');
      const no = create('button', 'b-btn', cancel);
      const yes = create('button', `b-btn ${danger ? 'is-danger' : 'is-primary'}`, accept);
      no.type = yes.type = 'button';
      no.onclick = () => closeLayer(layer, false);
      yes.onclick = () => closeLayer(layer, true);
      actions.append(no, yes);
      dialog.append(create('h2', '', title), create('p', '', text), actions);
      layer.append(dialog);
      layer.hidden = true;
      parent.append(layer);
      layer.addEventListener('b-close', ({ detail }) => {
        resolve(detail === true);
        void hide(layer).then(() => layer.remove());
      }, { once: true });
      void openLayer(layer);
    });
  }

  // ── Avisos ────────────────────────────────────────────────────────────────
  const toneIcons = { success: 'check', error: 'close', warning: 'warning', info: 'info' };
  function toast({ title, text = '', tone = 'info', time = 4000, parent }) {
    const host = parent ?? document.body;
    let stack = host.querySelector(':scope > .b-toasts');
    if (!stack) host.append(stack = create('div', 'b-toasts'));
    stack.setAttribute('aria-live', 'polite');
    const slot = create('div', 'b-toast-slot');
    const item = create('div', `b-toast is-${tone}`);
    item.setAttribute('role', 'status');
    const copy = create('div');
    copy.append(create('strong', '', title));
    if (text) copy.append(create('p', '', text));
    item.append(icon(toneIcons[tone] ?? 'info'), copy);
    slot.append(item);
    slot.dataset.motion = 'collapse';
    item.dataset.motion = 'right';
    let closing;
    // Primero se va el aviso y después se cierra su hueco: nunca las dos cosas a la vez.
    slot.close = () => (closing ??= hide(item).then(() => { item.hidden = false; item.style.visibility = 'hidden'; return remove(slot); }));
    stack.append(slot);
    item.hidden = true;
    void show(item);
    if (time) setTimeout(slot.close, time);
    item.onclick = slot.close;
    return slot;
  }

  // ── Ayuda al apuntar: data-tip="Texto" ────────────────────────────────────
  let tip;
  let tipTarget;
  function setTip(target) {
    if (target === tipTarget) return;
    tipTarget = target;
    if (!target) { if (tip) void hide(tip); return; }
    if (!tip) {
      tip = create('div', 'b-tip');
      tip.setAttribute('role', 'tooltip');
      tip.dataset.motion = 'fade';
      tip.hidden = true;
      document.body.append(tip);
    }
    tip.textContent = target.dataset.tip;
    void show(tip);
    const box = target.getBoundingClientRect();
    const above = box.top > tip.offsetHeight + 12;
    tip.style.left = `${Math.max(8, Math.min(innerWidth - tip.offsetWidth - 8, box.left + box.width / 2 - tip.offsetWidth / 2))}px`;
    tip.style.top = `${above ? box.top - tip.offsetHeight - 8 : box.bottom + 8}px`;
  }

  let capturing = null; // Botón que está esperando una tecla.

  // ── Campos ────────────────────────────────────────────────────────────────
  const fillSlider = (input) => {
    const { min = 0, max = 100, value } = input;
    input.style.setProperty('--fill', `${((value - (min || 0)) / ((max || 100) - (min || 0))) * 100}%`);
    const output = input.closest('.b-slider')?.querySelector('output');
    if (output) output.textContent = `${value}${output.dataset.unit ?? ''}`;
  };
  const prepare = (root) => {
    root.querySelectorAll?.('.b-slider input, .b-eq input').forEach(fillSlider);
    watchTabs(root);
  };

  function filterOptions(input) {
    const menu = input.closest('.b-menu');
    const query = input.value.trim().toLocaleLowerCase('es');
    let visible = 0;
    menu.querySelectorAll('[role="option"]').forEach((option) => {
      option.hidden = !option.textContent.toLocaleLowerCase('es').includes(query);
      visible += !option.hidden;
    });
    const none = menu.querySelector('.b-menu-none');
    if (none) none.hidden = visible > 0;
  }

  function addTag(box, text) {
    const value = text.trim();
    if (!value) return;
    const tag = create('span', 'b-tag', value);
    tag.dataset.motion = 'scale';
    const close = create('button');
    close.type = 'button';
    close.dataset.remove = '';
    close.setAttribute('aria-label', `Quitar ${value}`);
    close.append(icon('close'));
    tag.append(close);
    tag.hidden = true;
    box.insertBefore(tag, box.querySelector('input'));
    void show(tag);
  }

  // Doble tirador: los dos no se pueden cruzar.
  function fillRange(root, moved) {
    const [low, high] = root.querySelectorAll('input');
    if (Number(low.value) > Number(high.value)) (moved === low ? low : high).value = (moved === low ? high : low).value;
    const percent = (input) => `${((input.value - input.min) / (input.max - input.min)) * 100}%`;
    root.style.setProperty('--from', percent(low));
    root.style.setProperty('--to', percent(high));
    emit(root, 'b-change', [Number(low.value), Number(high.value)]);
  }

  // Color: plano de saturación y brillo, tono y código.
  function setColor(root, { hue, sat, value }) {
    const color = Object.assign((root.color ??= { hue: 355, sat: 0.85, value: 0.85 }), JSON.parse(JSON.stringify({ hue, sat, value })));
    const channel = (n) => {
      const k = (n + color.hue / 60) % 6;
      return Math.round(255 * color.value * (1 - color.sat * Math.max(0, Math.min(k, 4 - k, 1)))).toString(16).padStart(2, '0');
    };
    const hex = `#${channel(5)}${channel(3)}${channel(1)}`;
    root.style.setProperty('--hue', color.hue);
    root.style.setProperty('--sx', `${color.sat * 100}%`);
    root.style.setProperty('--sy', `${(1 - color.value) * 100}%`);
    const text = root.querySelector('[data-hex]');
    if (text !== document.activeElement) text.value = hex.toUpperCase();
    emit(root, 'b-change', hex);
  }
  function readHex(root, text) {
    const match = /^#?([\da-f]{2})([\da-f]{2})([\da-f]{2})$/i.exec(text.trim());
    if (!match) return;
    const [r, g, b] = match.slice(1).map((part) => parseInt(part, 16) / 255);
    const value = Math.max(r, g, b);
    const span = value - Math.min(r, g, b);
    const hue = !span ? 0 : 60 * (value === r ? ((g - b) / span + 6) % 6 : value === g ? (b - r) / span + 2 : (r - g) / span + 4);
    root.querySelector('.b-hue').value = hue;
    setColor(root, { hue, sat: value ? span / value : 0, value });
  }

  const drag = (event, onMove) => {
    event.target.setPointerCapture?.(event.pointerId);
    const controller = new AbortController();
    const { signal } = controller;
    addEventListener('pointermove', onMove, { signal });
    for (const end of ['pointerup', 'pointercancel']) addEventListener(end, () => controller.abort(), { signal });
  };
  document.addEventListener('pointerdown', (event) => {
    const plane = event.target.closest?.('.b-color-plane');
    if (plane) {
      const pick = ({ clientX, clientY }) => {
        const box = plane.getBoundingClientRect();
        const limit = (n) => Math.max(0, Math.min(1, n));
        setColor(plane.closest('.b-color'), { sat: limit((clientX - box.left) / box.width), value: 1 - limit((clientY - box.top) / box.height) });
      };
      pick(event);
      drag(event, pick);
      return;
    }
    const header = event.target.closest?.('.b-window > header');
    if (!header || event.target.closest('button')) return;
    const win = header.parentElement;
    const [x, y] = (win.style.translate || '0px 0px').split(' ').map(parseFloat);
    const start = win.getBoundingClientRect();
    const area = (win.offsetParent ?? document.documentElement).getBoundingClientRect();
    drag(event, ({ clientX, clientY }) => {
      // Nunca se sale de su zona, para no perderla de vista.
      const dx = Math.max(area.left - start.left, Math.min(area.right - start.right, clientX - event.clientX));
      const dy = Math.max(area.top - start.top, Math.min(area.bottom - start.bottom, clientY - event.clientY));
      win.style.translate = `${x + dx}px ${(y || 0) + dy}px`;
    });
  });

  function pressPin(pin, key) {
    const size = pin.querySelectorAll('.b-pin-dots i').length;
    let code = pin.code ?? '';
    code = key === 'back' ? code.slice(0, -1) : (code + key).slice(0, size);
    pin.code = code;
    pin.querySelectorAll('.b-pin-dots i').forEach((dot, index) => dot.classList.toggle('is-on', index < code.length));
    if (code.length < size) return;
    emit(pin, 'b-pin', code);
    setTimeout(() => { pin.code = ''; pin.querySelectorAll('.b-pin-dots i').forEach((dot) => dot.classList.remove('is-on')); }, 350);
  }

  function slide(root, step) {
    const track = root.querySelector('.b-carousel-track');
    const total = track.children.length;
    const index = ((Number(root.dataset.index) || 0) + step + total) % total;
    root.dataset.index = index;
    root.style.setProperty('--slide', index);
    root.querySelectorAll('.b-dots i').forEach((dot, i) => dot.classList.toggle('is-on', i === index));
  }

  /** Cambia un reloj <div class="b-clock"> por «04:59»: solo se mueven las cifras distintas. */
  function setClock(root, text) {
    if (root.children.length !== text.length) {
      root.replaceChildren(...[...text].map((char) => {
        if (!/\d/.test(char)) return create('b', '', char);
        const cell = create('span');
        cell.append(create('b', '', char));
        return cell;
      }));
      return;
    }
    [...text].forEach((char, index) => {
      const cell = root.children[index];
      const old = cell.lastElementChild;
      if (!old || old.textContent === char) return;
      const next = create('b', '', char);
      cell.replaceChildren(old, next);
      if (reduced.matches) { old.remove(); return; }
      old.animate({ transform: ['none', 'translateY(-100%)'], opacity: [1, 0] }, { duration, easing, fill: 'forwards' }).onfinish = () => old.remove();
      next.animate({ transform: ['translateY(100%)', 'none'], opacity: [0, 1] }, { duration, easing });
    });
  }

  /** Rueda de acciones: `Blast.radial([{ label, icon, run }])`. */
  function radial(items, title = '') {
    const root = create('div', 'b-radial');
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '-105 -105 210 210');
    const center = create('strong', '', title);
    root.append(svg, center);
    const step = (Math.PI * 2) / items.length;
    const point = (radius, angle) => `${(Math.sin(angle) * radius).toFixed(2)} ${(-Math.cos(angle) * radius).toFixed(2)}`;
    items.forEach((item, index) => {
      const middle = index * step;
      const gap = 0.02;
      const [from, to] = [middle - step / 2 + gap, middle + step / 2 - gap];
      const path = document.createElementNS(svg.namespaceURI, 'path');
      const big = step > Math.PI ? 1 : 0;
      path.setAttribute('d', `M${point(45, from)}L${point(104, from)}A104 104 0 ${big} 1 ${point(104, to)}L${point(45, to)}A45 45 0 ${big} 0 ${point(45, from)}Z`);
      path.setAttribute('role', 'button');
      path.setAttribute('aria-label', item.label);
      path.setAttribute('tabindex', '0');
      const label = (text) => () => { center.textContent = text; };
      for (const name of ['pointerenter', 'focus']) path.addEventListener(name, label(item.label));
      for (const name of ['pointerleave', 'blur']) path.addEventListener(name, label(title));
      path.addEventListener('click', () => item.run?.(item));
      path.addEventListener('keydown', ({ key }) => { if (key === 'Enter') item.run?.(item); });
      svg.append(path);
      const image = icon(item.icon);
      image.style.left = `${105 + Math.sin(middle) * 75}px`;
      image.style.top = `${105 - Math.cos(middle) * 75}px`;
      root.append(image);
    });
    return root;
  }

  // data-copy="texto": lo copia y, si el botón tiene dos textos, enseña el segundo un momento.
  const copied = new WeakMap();
  function copy(el) {
    const field = document.createElement('textarea');
    field.value = el.dataset.copy;
    document.body.append(field);
    field.select();
    document.execCommand('copy'); // FiveM no da acceso al portapapeles moderno.
    field.remove();
    el.setAttribute('aria-pressed', 'true');
    clearTimeout(copied.get(el));
    copied.set(el, setTimeout(() => el.setAttribute('aria-pressed', 'false'), 1600));
    emit(el, 'b-change', el.dataset.copy);
  }

  // Cambia el contenido de una pieza sin moverla: se desvanece, cambia y vuelve.
  // Si se pide otro cambio mientras tanto, solo se aplica el último.
  const turns = new WeakMap();
  async function swap(el, change) {
    const turn = (turns.get(el) ?? 0) + 1;
    turns.set(el, turn);
    if (reduced.matches) return change(el);
    const out = el.animate({ opacity: 0 }, { duration: 110, easing, fill: 'forwards' });
    await Promise.race([out.finished.catch(() => {}), new Promise((resolve) => setTimeout(resolve, 310))]);
    if (turn !== turns.get(el)) return out.cancel();
    change(el);
    out.cancel();
    el.animate({ opacity: [0, 1] }, { duration: 160, easing });
  }

  // Enlaces entre pantallas: <button class="b-link" data-link="persona" data-ref="4">Ana</button>.
  // Emiten b-link con sus data-*; a dónde llevan lo decide cada interfaz. Se atienden antes
  // que nada para que pulsar el nombre no pulse también la fila donde está.
  document.addEventListener('click', (event) => {
    const link = event.target.closest?.('[data-link]');
    if (!link) return;
    event.preventDefault();
    event.stopPropagation();
    for (const root of [...openDrops]) toggleDrop(root, false);
    if (link.disabled || link.getAttribute('aria-disabled') === 'true') return;
    const { link: kind, ...rest } = link.dataset;
    emit(link, 'b-link', { kind, ...rest });
  }, true);

  /** Apunta por dónde va cada lista. Devuelve la función que la deja igual. */
  function keepScroll(root) {
    const spots = [root, ...root.querySelectorAll('*')].filter((el) => el.scrollTop || el.scrollLeft).map((el) => [el, el.scrollTop, el.scrollLeft]);
    return () => spots.forEach(([el, top, left]) => { el.scrollTop = top; el.scrollLeft = left; });
  }

  /**
   * El camino de vuelta de los enlaces, con su botón «Volver a …».
   * push({ label, back, drop }): back regresa; drop suelta lo guardado si ya no se va a volver.
   */
  function trail(button, { limit = 10 } = {}) {
    const steps = [];
    const text = button.querySelector('[data-label]');
    let busy = false;
    function draw() {
      const last = steps.at(-1);
      if (last) text.textContent = `Volver a ${last.label}`;
      void (last ? show(button) : hide(button));
    }
    async function back() {
      if (busy || !steps.length) return false;
      busy = true;
      const step = steps.pop();
      draw();
      try { await step.back(); } finally { busy = false; }
      return true;
    }
    button.addEventListener('click', back);
    return {
      back,
      push(step) { steps.push(step); while (steps.length > limit) steps.shift().drop?.(); draw(); },
      clear() { steps.splice(0).forEach((step) => step.drop?.()); draw(); },
      get size() { return steps.length; },
    };
  }

  document.addEventListener('click', (event) => {
    const { target } = event;
    if (!(target instanceof Element)) return;
    for (const root of [...openDrops]) if (!root.contains(target)) toggleDrop(root, false);

    const hit = (selector) => target.closest(selector);
    let el;
    if ((el = hit('[data-drop]'))) {
      const root = el.closest('.b-drop');
      toggleDrop(root, !isShown(dropParts(root).menu));
    } else if ((el = hit('.b-drop [role="option"]'))) pickOption(el.closest('.b-drop'), el);
    else if ((el = hit('.b-drop .b-menu [role="menuitem"]'))) toggleDrop(el.closest('.b-drop'), false);
    else if ((el = hit('[role="tab"]')) && el.closest('.b-tabs')) pickTab(el);
    else if ((el = hit('[data-step]'))) {
      const input = el.closest('.b-number').querySelector('input');
      input[Number(el.dataset.step) > 0 ? 'stepUp' : 'stepDown']();
      input.dispatchEvent(new Event('input', { bubbles: true }));
      input.dispatchEvent(new Event('change', { bubbles: true }));
    } else if ((el = hit('[data-fold]'))) {
      const body = el.parentElement.querySelector(':scope > .b-fold-body');
      body.dataset.motion = 'collapse';
      el.setAttribute('aria-expanded', !isShown(body));
      void toggle(body);
    } else if ((el = hit('[data-remove]'))) void remove(el.closest('[data-motion]'));
    else if ((el = hit('.b-pin [data-key]'))) pressPin(el.closest('.b-pin'), el.dataset.key);
    else if ((el = hit('[data-slide]'))) slide(el.closest('.b-carousel'), Number(el.dataset.slide));
    else if ((el = hit('[data-capture]'))) { capturing = el; el.dataset.previous = el.textContent; el.textContent = 'Pulsa una tecla…'; }
    else if ((el = hit('[data-close-layer]'))) void closeLayer(el.closest('.b-layer'));
    else if (target.matches('.b-layer') && target.dataset.locked === undefined) void closeLayer(target);
    else if ((el = hit('[data-copy]'))) copy(el);
    else if ((el = hit('[data-pick] [aria-pressed]:not(.b-icon-btn)'))) {
      // Elección única: al marcar una, se sueltan las demás del grupo.
      if (el.getAttribute('aria-pressed') === 'true') return;
      el.closest('[data-pick]').querySelectorAll('[aria-pressed]:not(.b-icon-btn)').forEach((item) => item.setAttribute('aria-pressed', item === el));
      emit(el, 'b-change', el.dataset.value ?? true);
    }
    else if ((el = hit('.b-btn[aria-pressed], .b-icon-btn[aria-pressed], .b-choice[aria-pressed]'))) {
      const pressed = el.getAttribute('aria-pressed') !== 'true';
      el.setAttribute('aria-pressed', pressed);
      emit(el, 'b-change', pressed);
    } else if ((el = hit('.b-search [data-clear]'))) {
      const input = el.closest('.b-search').querySelector('input');
      input.value = '';
      input.dispatchEvent(new Event('input', { bubbles: true }));
      input.focus();
    }
  });

  document.addEventListener('input', ({ target }) => {
    if (target.matches('.b-slider input')) fillSlider(target);
    else if (target.matches('.b-menu input')) filterOptions(target);
    else if (target.matches('.b-range input')) fillRange(target.parentElement, target);
    else if (target.matches('.b-hue')) setColor(target.closest('.b-color'), { hue: Number(target.value) });
    else if (target.matches('[data-hex]')) readHex(target.closest('.b-color'), target.value);
    else if (target.matches('.b-eq input')) fillSlider(target);
  });

  document.addEventListener('keydown', (event) => {
    const { key, target } = event;
    if (capturing) {
      event.preventDefault();
      event.stopImmediatePropagation();
      capturing.textContent = key === 'Escape' ? capturing.dataset.previous : key === ' ' ? 'Espacio' : key.length === 1 ? key.toUpperCase() : key;
      emit(capturing, 'b-change', capturing.textContent);
      capturing = null;
      return;
    }
    if (key === 'Enter' && target.matches?.('.b-tags input')) {
      event.preventDefault();
      addTag(target.parentElement, target.value);
      target.value = '';
      return;
    }
    if (key === 'Escape') {
      const drop = [...openDrops].at(-1);
      const layer = layers.at(-1);
      if (drop) { toggleDrop(drop, false); dropParts(drop).trigger.focus(); }
      else if (layer && layer.dataset.locked === undefined) void closeLayer(layer);
      else return;
      // La interfaz de debajo no debe cerrarse con el mismo Escape.
      event.preventDefault();
      event.stopImmediatePropagation();
      return;
    }
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[key];
    const group = step && target.closest?.('.b-menu, .b-tabs');
    if (group && !(target.matches('input') && /Left|Right/.test(key))) {
      const items = [...group.querySelectorAll('button, input')].filter((item) => item.offsetParent && !item.disabled);
      const next = items[(items.indexOf(target) + step + items.length) % items.length];
      event.preventDefault();
      next?.focus();
      if (next?.matches('[role="tab"]')) pickTab(next);
      return;
    }
    if (key === 'Tab' && layers.length) {
      const dialog = layers.at(-1).querySelector('[role="dialog"]') ?? layers.at(-1);
      if (layers.at(-1).closest('[data-quiet]')) return;
      const items = [...dialog.querySelectorAll(focusable)].filter((item) => item.offsetParent);
      const edge = event.shiftKey ? items[0] : items.at(-1);
      if (!items.length || document.activeElement === edge || !dialog.contains(document.activeElement)) {
        event.preventDefault();
        (event.shiftKey ? items.at(-1) : items[0])?.focus();
      }
    }
  }, true);

  document.addEventListener('pointerover', ({ target }) => setTip(target.closest?.('[data-tip]') ?? null));
  document.addEventListener('focusin', ({ target }) => { if (target.matches(':focus-visible')) setTip(target.closest('[data-tip]')); });
  document.addEventListener('focusout', () => setTip(null));
  document.documentElement.addEventListener('pointerleave', () => setTip(null));

  // Prepara también lo que cada interfaz vaya creando.
  new MutationObserver((records) => {
    for (const { addedNodes } of records) for (const node of addedNodes) if (node.nodeType === 1) prepare(node.parentElement ?? node);
  }).observe(document.documentElement, { childList: true, subtree: true });
  document.addEventListener('DOMContentLoaded', () => prepare(document));
  prepare(document);

  window.Blast = {
    show, hide, toggle, isShown, add, remove, open: openLayer, close: closeLayer, confirm, toast, icon, addTag, jump, setClock, radial,
    swap, trail, keepScroll,
    icons: Object.keys(paths), motions: Object.keys(motions),
  };
})();
