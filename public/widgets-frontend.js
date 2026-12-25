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

  function toggleAccordion(button) {
    var item = button.closest('.emb-acc-item');
    var group = button.closest('.emb-accordion');
    if (!item || !group) return;
    var body = item.querySelector('.emb-acc-body');
    if (!body) return;
    var isToggle = group.getAttribute('data-acc-mode') === 'toggle';
    var willOpen = body.style.display === 'none';
    if (!isToggle) {
      var items = group.querySelectorAll('.emb-acc-item');
      for (var i = 0; i < items.length; i++) {
        if (items[i] === item) continue;
        var otherBody = items[i].querySelector('.emb-acc-body');
        var otherBtn = items[i].querySelector('.emb-acc-title');
        if (otherBody) otherBody.style.display = 'none';
        if (otherBtn) {
          otherBtn.classList.remove('active');
          otherBtn.setAttribute('aria-expanded', 'false');
        }
      }
    }
    body.style.display = willOpen ? 'block' : 'none';
    button.classList.toggle('active', willOpen);
    button.setAttribute('aria-expanded', willOpen ? 'true' : 'false');
  }

  document.addEventListener('click', function (event) {
    var target = event.target;
    if (!target || !target.closest) return;
    var accButton = target.closest('.emb-accordion button.emb-acc-title');
    if (accButton) {
      toggleAccordion(accButton);
      return;
    }
    var button = target.closest('.emb-tabs button[data-tab-idx]');
    if (!button) return;
    if (!button.parentElement || !button.parentElement.classList.contains('emb-tabs-headers')) return;
    activateTab(button);
  });
})();
