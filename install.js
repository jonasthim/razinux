const tabList = document.querySelector('.package-tabs');
const panels = Array.from(document.querySelectorAll('.package-panel'));

function selectPackage(activeIndex, focusTab = false) {
  const tabs = Array.from(tabList.children);
  tabs.forEach((tab, index) => {
    const active = index === activeIndex;
    tab.setAttribute('aria-selected', String(active));
    tab.tabIndex = active ? 0 : -1;
    panels[index].hidden = !active;
  });

  if (focusTab) tabs[activeIndex].focus();
}

panels.forEach((panel, index) => {
  const tab = document.createElement('button');
  tab.type = 'button';
  tab.id = `${panel.id}-tab`;
  tab.textContent = panel.dataset.package;
  tab.setAttribute('role', 'tab');
  tab.setAttribute('aria-controls', panel.id);
  tab.addEventListener('click', () => selectPackage(index));
  tab.addEventListener('keydown', (event) => {
    let next;
    switch (event.key) {
      case 'ArrowLeft': next = (index + panels.length - 1) % panels.length; break;
      case 'ArrowRight': next = (index + 1) % panels.length; break;
      case 'Home': next = 0; break;
      case 'End': next = panels.length - 1; break;
      default: return;
    }
    event.preventDefault();
    selectPackage(next, true);
  });
  panel.setAttribute('role', 'tabpanel');
  panel.setAttribute('aria-labelledby', tab.id);
  panel.tabIndex = 0;
  tabList.append(tab);
});

tabList.setAttribute('role', 'tablist');
selectPackage(0);
tabList.hidden = false;
