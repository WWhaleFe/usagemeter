import { act } from '../lib/api.svelte';
export const preview = $state({ place: 't' });
let users = 0;
let closeTimer: ReturnType<typeof setTimeout> | undefined;
let open = false;
let queue = Promise.resolve();
// 바꿀 때마다 앱에 알려 보여 줄 시간을 늘린다. 앱이 먼저 닫은 뒤에도 다시 뜬다.
function send(place: string | null, fixed = false, tap = false, view?: string) {
  if (!place && !open) return;
  open = !!place;
  queue = queue.then(async () => { await act('slimePreview', place ? { place, fixed, tap, view } : {}); }).catch(() => {});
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
/** 바꾼 모습을 잠깐만 보여 주고 가라앉힌다. fixed가 아니면 설정 창을 덜 가리는 자리에 띄운다. tap이면 상자 대신 여는 버튼을, view가 있으면 그 보기를 보인다. */
export function flashPreview(place: string, fixed: boolean, tap: boolean, view?: string) {
  send(place, fixed, tap, view);
  clearTimeout(flashTimer);
  flashTimer = setTimeout(() => send(null), 5000);
}
