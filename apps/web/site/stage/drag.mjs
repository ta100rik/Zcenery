// Dragging with a mouse or finger. Links and buttons inside the element keep working.

// Calls `move` with how far the pointer went right and down since the last call, as parts of the element's size.
export function onDrag(element, move) {
  let last = null;
  const stop = () => {
    last = null;
    element.classList.remove('dragging');
  };
  element.addEventListener('pointerdown', (event) => {
    if (event.target.closest('a, button')) return;
    last = event;
    element.setPointerCapture(event.pointerId);
    element.classList.add('dragging');
  });
  element.addEventListener('pointermove', (event) => {
    if (!last || event.pointerId !== last.pointerId) return;
    move((event.clientX - last.clientX) / element.clientWidth, (event.clientY - last.clientY) / element.clientHeight);
    last = event;
  });
  element.addEventListener('pointerup', stop);
  element.addEventListener('pointercancel', stop);   // the browser took over, to scroll the page
}
