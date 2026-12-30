const es = document.documentElement.lang === 'es';
const search = document.querySelector('#filter');
const cards = [...document.querySelectorAll('#cards a')];
const normalize = value => value.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim();
document.querySelector('#search').hidden = false;
search.oninput = () => {
  const query = normalize(search.value);
  let visible = 0;
  for (const card of cards) {
    card.hidden = !normalize(card.textContent).includes(query);
    if (!card.hidden) visible++;
  }
  document.querySelector('#count').textContent = visible + ' / ' + cards.length;
  document.querySelector('#empty').hidden = visible !== 0;
};
const scene = document.querySelector('#scene');
for (const thumb of document.querySelectorAll('.gallery a')) {
  thumb.onclick = event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    document.querySelector('.gallery [aria-current]').removeAttribute('aria-current');
    thumb.setAttribute('aria-current', 'true');
    document.querySelector('#full').href = scene.src = thumb.href;
    scene.alt = thumb.getAttribute('aria-label');
  };
}
function bindCopy(button, targetEl) {
  const original = button.textContent;
  button.hidden = false;
  button.setAttribute('aria-live', 'polite');
  let timer;
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(targetEl.textContent.trim());
      button.textContent = es ? 'Copiado' : 'Copied';
    } catch {
      const range = document.createRange();
      range.selectNodeContents(targetEl);
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      button.textContent = es ? 'Copia manual' : 'Copy manually';
    }
    clearTimeout(timer);
    timer = setTimeout(() => { button.textContent = original; }, 2200);
  };
}
const heroCopy = document.querySelector('#copy-install');
if (heroCopy) bindCopy(heroCopy, document.querySelector('#install-cmd'));
for (const button of document.querySelectorAll('.snippet button')) {
  bindCopy(button, button.parentElement.nextElementSibling);
}
