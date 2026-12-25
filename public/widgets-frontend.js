/* Embroidery frontend widget behaviours (SSR pages).
   Small, dependency-free, delegated handlers. */
(function () {
  'use strict';

  function activateTab(button) {
    var tabs = button.closest('.emb-tabs');
    if (!tabs) return;
    var buttons = tabs.querySelectorAll('.emb-tabs-headers > button[data-tab-idx]');
    var panels = tabs.querySelectorAll('.emb-tabs-panels > .emb-tab-panel');
    var index = -1;
    for (var i = 0; i < buttons.length; i++) {
      if (buttons[i] === button) {
        index = i;
        break;
      }
    }
    if (index === -1) return;
    for (var b = 0; b < buttons.length; b++) {
      var active = b === index;
      buttons[b].classList.toggle('active', active);
      buttons[b].setAttribute('aria-selected', active ? 'true' : 'false');
    }
    for (var p = 0; p < panels.length; p++) {
      panels[p].style.display = p === index ? 'block' : 'none';
    }
  }

  document.addEventListener('click', function (event) {
    var target = event.target;
    if (!target || !target.closest) return;
    var button = target.closest('.emb-tabs button[data-tab-idx]');
    if (!button) return;
    if (!button.parentElement || !button.parentElement.classList.contains('emb-tabs-headers')) return;
    activateTab(button);
  });
})();
