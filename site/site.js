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
const liveStatus = document.querySelector('#copy-status');
const copyTimers = new WeakMap();
const originals = new WeakMap();
let lastAnnouncement = '';
for (const button of document.querySelectorAll('button[command="--copy"]')) {
  originals.set(button, button.textContent);
  button.hidden = false;
}
function announce(message) {
  if (!liveStatus) return;
  let text = message;
  if (text === lastAnnouncement) text += '\u00A0';
  lastAnnouncement = text;
  liveStatus.textContent = '';
  requestAnimationFrame(() => { liveStatus.textContent = text; });
}
async function runCopy(button, targetEl) {
  const original = originals.get(button) || button.textContent;
  clearTimeout(copyTimers.get(button));
  button.removeAttribute('data-copied');
  button.removeAttribute('data-failed');
  let label;
  try {
    await navigator.clipboard.writeText(targetEl.textContent.trim());
    label = es ? 'Copiado' : 'Copied';
    button.setAttribute('data-copied', '');
  } catch {
    const range = document.createRange();
    range.selectNodeContents(targetEl);
    const selection = window.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    label = es ? 'Copia manual' : 'Copy manually';
    button.setAttribute('data-failed', '');
  }
  button.textContent = label;
  announce(label);
  copyTimers.set(button, setTimeout(() => {
    button.textContent = original;
    button.removeAttribute('data-copied');
    button.removeAttribute('data-failed');
  }, 2200));
}
if ('CommandEvent' in window) {
  document.addEventListener('command', event => {
    if (event.command !== '--copy' || !event.source || !event.target) return;
    runCopy(event.source, event.target);
  }, true);
} else {
  document.addEventListener('click', event => {
    if (event.defaultPrevented) return;
    const button = event.target.closest('button[command="--copy"]');
    if (!button) return;
    const target = document.getElementById(button.getAttribute('commandfor'));
    if (target) runCopy(button, target);
  });
}
