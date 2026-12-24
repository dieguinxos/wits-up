// Minimizar, maximizar y cerrar, en lugar de la barra de Windows.
{
  const v = window.__TAURI__.window.getCurrentWindow();
  const caja = document.createElement('div');
  caja.className = 'ventana';
  caja.innerHTML = `<button type="button" aria-label="Minimizar"><svg viewBox="0 0 12 12"><path d="M1.500 6h9"/></svg></button>
    <button type="button" aria-label="Maximizar"><svg class="maximizar" viewBox="0 0 12 12"><rect x="1.700" y="1.700" width="8.600" height="8.600" rx="2"/></svg><svg class="restaurar" viewBox="0 0 12 12"><rect x="1.200" y="3.700" width="7.100" height="7.100" rx="1.800"/><path d="M4 1.200h4.800a2 2 0 0 1 2 2V8"/></svg></button>
    <button type="button" aria-label="Cerrar"><svg viewBox="0 0 12 12"><path d="m2 2 8 8M10 2l-8 8"/></svg></button>`;
  const asa = document.createElement('div');
  asa.className = 'asa';
  asa.setAttribute('data-tauri-drag-region', '');
  document.body.append(asa, caja);
  const [min, max, fin] = caja.children;
  min.onclick = () => v.minimize();
  max.onclick = () => v.toggleMaximize();
  fin.onclick = () => v.close();
  const mirar = async () => {
    const m = await v.isMaximized();
    document.body.classList.toggle('maximizada', m);
    max.setAttribute('aria-label', m ? 'Restaurar' : 'Maximizar');
  };
  addEventListener('resize', mirar);
  mirar();
}
