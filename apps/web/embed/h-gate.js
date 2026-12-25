(function () {
  'use strict';

  const TEMPLATE = `
<style>
  :host {
    display: inline-block;
    width: 40px;                          /* GATE_SIZE = spacing-10 */
    height: 40px;
    position: relative;
    user-select: none;
    cursor: grab;
  }
  :host([state="drag"]) { cursor: grabbing; }

  /* ホバー枠 (purple-400) + 背景の空き (paper)。
     source order が body より先なので、body (本体) の背景で内側を隠し、
     枠と空きの「ring」だけが host の外側に visible になる。 */
  .hover-frame,
  .hover-gap {
    position: absolute;
    display: none;
    pointer-events: none;
  }
  .hover-frame {
    inset: -4px;                          /* body_rect.expand(4.0) */
    border-radius: 10px;
    background: var(--purple-400);        /* Flexoki purple-400 / gate_hover_border */
  }
  .hover-gap {
    inset: -2px;                          /* 2 px の paper 帯 */
    border-radius: 8px;
    background: var(--bg);                /* Flexoki bg / paper */
  }
  :host([state="hover"]) .hover-frame,
  :host(:not([state]):hover) .hover-frame { display: block; }
  :host([state="hover"]) .hover-gap,
  :host(:not([state]):hover) .hover-gap { display: block; }

  /* 本体 (cyan-400) + paper グリフ。共通クロムは gate-chrome.html、H 字形は h-gate.html と一致。 */
  .body {
    position: absolute;
    inset: 0;
    background: var(--cyan-400);          /* Flexoki cyan-400 / box_fill */
    border-radius: 6px;                   /* rounded-md = CornerRadius::same(6) */
    color: var(--bg);                     /* paper グリフ (SVG path の currentColor) */
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 120ms ease-out;
  }
  :host([state="drag"]) .body {
    background: var(--purple-600);        /* Flexoki purple-600 / drag_fill */
  }
  .body > svg {
    width: 100%;
    height: 100%;
    display: block;
    pointer-events: none;
  }
</style>
<div class="hover-frame"></div>
<div class="hover-gap"></div>
<div class="body">
  <!-- Geist の "H" アウトライン。path d は apps/web/assets/icons/h.svg と完全一致。 -->
  <svg viewBox="0 0 48 48" aria-hidden="true">
    <g transform="translate(13.391 34.565) scale(0.029760 -0.029760)">
      <path d="M92 0V710H178V399H535V710H621V0H535V315H178V0Z" fill="currentColor"/>
    </g>
  </svg>
</div>
`;

  class HGate extends HTMLElement {
    constructor() {
      super();
      this.attachShadow({ mode: 'open' }).innerHTML = TEMPLATE;
    }
  }

  customElements.define('h-gate', HGate);
})();
