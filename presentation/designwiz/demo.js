const palettePicker = document.querySelector('#palettes');
const activeProduct = document.querySelector('#active-product');
palettePicker.addEventListener('change', (event) => {
  const product = event.target;
  if (product.name !== 'palette') return;
  document.documentElement.dataset.wizProduct = product.value;
  activeProduct.textContent = product.labels[0].textContent.trim();
});

const allFolders = document.querySelector('#all-folders');
const folders = [...document.querySelectorAll('.subfolder')];
function updateSelection() {
  const selected = folders.filter((item) => item.checked).length;
  allFolders.checked = selected === folders.length;
  allFolders.indeterminate = selected > 0 && selected < folders.length;
}
folders.forEach((item) => item.addEventListener('change', updateSelection));
allFolders.addEventListener('change', () => {
  folders.forEach((item) => { item.checked = allFolders.checked; });
  updateSelection();
});
updateSelection();

const form = document.querySelector('#sample-form');
const formStatus = document.querySelector('#form-status');
form.addEventListener('submit', (event) => {
  event.preventDefault();
  formStatus.textContent = 'Settings applied to this preview.';
});
form.addEventListener('reset', () => {
  formStatus.textContent = '';
});
