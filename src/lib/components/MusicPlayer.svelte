<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import musicUrl from '../../assets/music/night-window.mp3';
  import { app } from '../state.svelte';

  let audio: HTMLAudioElement | undefined = $state();
  let fadeRaf = 0;
  let gestureArmed = false;

  function targetVolume() {
    return app.musicEnabled ? (app.musicVolume / 100) * 0.62 : 0;
  }

  function armGesture() {
    if (gestureArmed || typeof window === 'undefined') return;
    gestureArmed = true;
    const unlock = () => {
      window.removeEventListener('pointerdown', unlock);
      window.removeEventListener('keydown', unlock);
      gestureArmed = false;
      if (app.screen === 'menu' && app.musicEnabled && app.musicVolume > 0) {
        void startMusic();
      }
    };
    window.addEventListener('pointerdown', unlock, { passive: true });
    window.addEventListener('keydown', unlock, { passive: true });
  }

  async function startMusic() {
    if (!audio) return;
    try {
      await audio.play();
    } catch {
      armGesture();
    }
  }

  function fadeTo(target: number, pauseAtEnd = false) {
    if (!audio) return;
    cancelAnimationFrame(fadeRaf);
    const start = audio.volume;
    const startedAt = performance.now();
    const duration = 620;
    const tick = () => {
      if (!audio) return;
      const t = Math.min(1, (performance.now() - startedAt) / duration);
      const eased = 1 - Math.pow(1 - t, 2);
      audio.volume = Math.max(0, Math.min(1, start + (target - start) * eased));
      if (t < 1) fadeRaf = requestAnimationFrame(tick);
      else if (pauseAtEnd && target === 0) audio.pause();
    };
    fadeRaf = requestAnimationFrame(tick);
  }

  onMount(() => {
    if (!audio) return;
    audio.volume = 0;
    audio.load();
  });

  // Music lives only in the start menu. Changing the volume or the music
  // switch takes effect immediately; leaving the menu fades the track out.
  $effect(() => {
    const el = audio;
    const inMenu = app.screen === 'menu';
    const enabled = app.musicEnabled;
    const vol = app.musicVolume;
    if (!el) return;
    if (inMenu && enabled && vol > 0) {
      void startMusic();
      fadeTo(targetVolume());
    } else {
      fadeTo(0, true);
    }
  });

  onDestroy(() => {
    cancelAnimationFrame(fadeRaf);
    if (audio) {
      audio.pause();
      audio.src = '';
    }
  });
</script>

<audio bind:this={audio} src={musicUrl} loop preload="auto" aria-hidden="true"></audio>
