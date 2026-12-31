/** 색 계산. h 0~360, s·v 0~1. */
export type Hsv = [number, number, number];
export const isHex = (v: string) => /^#[0-9a-f]{6}$/i.test(v);
export const sameHex = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
export function hsv(hex: string): Hsv {
  const [r, g, b] = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255);
  const max = Math.max(r, g, b), d = max - Math.min(r, g, b);
  const h = !d ? 0 : max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, max ? d / max : 0, max];
}
export function hex([h, s, v]: Hsv): string {
  return '#' + [5, 3, 1].map(n => {
    const k = (n + h / 60) % 6;
    return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255).toString(16).padStart(2, '0');
  }).join('');
}
/** 여덟 계열을 옅은 색에서 짙은 색으로 네 단계씩, 마지막 줄은 무채색. */
export const palette = [
  '#ffb3ad', '#ffd0b0', '#ffe6a8', '#cfe8a8', '#b5e6e4', '#c9e4f5', '#e6d3fa', '#fbd3e2',
  '#ff8a80', '#ffab7a', '#ffcf66', '#a9cf6a', '#7fd0cf', '#8ec5f0', '#c9aef2', '#f0a3c0',
  '#ee6c75', '#d97857', '#f4b854', '#409332', '#4ab4b7', '#4a82e8', '#8f7fe0', '#d46a9f',
  '#b83b48', '#a44a2a', '#b57a14', '#2a6420', '#1f7378', '#22458a', '#5a48a8', '#923562',
  '#ffffff', '#e2e5e9', '#c4c8ce', '#959aa3', '#6d727b', '#44484f', '#22252a', '#000000'
];
