import { onDestroy } from 'svelte';
import { ui, set } from '../lib/api.svelte';
import { defaults } from './defaults';
import { mergedColors, type Config } from './art';

export const device = () => ui.s?.platform === 'win' ? 'win' : ui.s?.displays.some(d => d.notch) ? 'notch' : 'mac';

/** 상자 설정을 읽고 바꾼다. 끄는 동안에는 고른 값을 먼저 보여 주고 모아서 저장한다. 컴포넌트를 만들 때 부른다. */
export function useConfig() {
  let drafts = $state<Config>({});
  let pending: Config = {};
  let timer: ReturnType<typeof setTimeout> | undefined;
  const config = $derived({ ...defaults, ...ui.s?.slime, ...drafts, aiColors: mergedColors(ui.s?.providers || [], ({ ...ui.s?.slime, ...drafts } as Config).aiColors) } as Config);
  $effect(() => {
    const saved = ui.s?.slime as Config | null;
    if (!saved) return;
    for (const key of Object.keys(drafts)) if (JSON.stringify(saved[key]) === JSON.stringify(drafts[key])) delete drafts[key];
  });
  function flush() {
    clearTimeout(timer); timer = undefined;
    if (!Object.keys(pending).length) return;
    const patch = pending; pending = {};
    void set('slime',patch);
  }
  function change(patch: Config, delayed = false) {
    Object.assign(drafts,patch);
    if (delayed) {
      Object.assign(pending,patch);
      if (!timer) timer = setTimeout(flush,60);
    } else { flush(); void set('slime',patch); }
  }
  onDestroy(flush);
  return { get config() { return config; }, change };
}
