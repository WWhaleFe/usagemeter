import { act } from '../lib/api.svelte';
export const preview = $state({ place: 't' });
let users = 0;
let closeTimer: ReturnType<typeof setTimeout> | undefined;
let lastPlace: string | null = null;
let queue = Promise.resolve();
function send(place: string | null, fixed = false) {
  if (lastPlace === place) return;
  lastPlace = place;
  queue = queue.catch(() => {}).then(async () => { await act('slimePreview', place ? { place, fixed } : {}); }).catch(() => { lastPlace = null; });
}
export function holdPreview() {
  users++;
  clearTimeout(closeTimer);
  return () => {
    users--;
    // 상자 화면끼리 이동할 때 다음 컴포넌트가 이어받을 시간을 준다.
    closeTimer = setTimeout(() => { if (!users) { clearTimeout(flashTimer); send(null); } }, 0);
  };
}
let flashTimer: ReturnType<typeof setTimeout> | undefined;
/** 바꾼 모습을 잠깐만 보여 주고 가라앉힌다. fixed가 아니면 설정 창을 덜 가리는 자리에 띄운다. */
export function flashPreview(place: string, fixed: boolean) {
  send(place, fixed);
  clearTimeout(flashTimer);
  flashTimer = setTimeout(() => send(null), 5000);
}
