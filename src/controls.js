// Spicetify's legacy playbar widget lookup needs both classes.
// Let the extension register its own button, style and handlers.
(() => {
  const selector = '[data-testid="now-playing-widget-v2"]';
  const barSelector = '[data-testid="now-playing-bar"]';
  let bar;
  const observer = new MutationObserver(records => {
    if (records.some(record => Array.from(record.addedNodes).some(node =>
      node.nodeType === 1 && (node.matches(selector) || node.querySelector(selector))
    ))) attach();
  });

  function attach() {
    const root = document.querySelector(barSelector);
    if (!root) return;
    if (bar !== root) {
      observer.disconnect();
      bar = root;
      observer.observe(bar, { childList: true, subtree: true });
    }
    const widget = bar.querySelector(selector);
    if (!widget) return;
    if (!bar.querySelector('.main-nowPlayingBar-left') && widget.parentElement !== bar)
      widget.parentElement.classList.add('main-nowPlayingBar-left');
    if (!bar.querySelector('.main-nowPlayingWidget-nowPlaying'))
      widget.classList.add('main-nowPlayingWidget-nowPlaying');
  }
  function start(remaining) {
    attach();
    if (remaining && !bar) setTimeout(() => start(remaining - 1), 500);
  }
  start(60);
  window.Spicetify?.Player?.addEventListener?.('songchange', attach);
})();
