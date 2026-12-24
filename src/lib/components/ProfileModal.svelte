<script lang="ts">
  import AchievementIcon from './AchievementIcon.svelte';
  import Icon from './Icon.svelte';
  import { app } from '../state.svelte';
  import { profile } from '../profile.svelte';
  import { ACHIEVEMENTS } from '../achievements';
  import { playSound } from '../sound';

  const ru = {
    kicker: 'Дворовая книжка',
    title: 'Статистика',
    close: 'Закрыть статистику',
    walletLabel: 'Дворовые рубли',
    walletNote: 'Игровые деньги. Настоящие не выводятся — только на новые столы и самоуважение.',
    games: 'Игры', wins: 'Победы', losses: 'Поражения', streak: 'Серия', streakHint: 'сейчас / рекорд',
    pagonTitle: 'Пагоны', pagonModes: (hung: number, got: number) => `${hung} повесил · ${got} получил`,
    durakLine: (games: number, wins: number) => `Дурак: ${games} партий · ${wins} побед`,
    pokerLine: (games: number, wins: number) => `Холдем: ${games} турниров · ${wins} побед`,
    achKicker: 'Награды', achTitle: 'Ачивки', achCount: (done: number, total: number) => `${done} из ${total}`,
    tiers: { common: 'Дворовая', rare: 'Редкая', epic: 'Эпическая', legendary: 'Легендарная' },
    unlocked: 'Получено', unlockedOn: (date: string) => `Получено ${date}`, reward: 'награда',
    inProgress: 'В процессе', locked: 'Ещё не взято',
    localOnly: 'Прогресс хранится только на этом устройстве.',
    done: 'Закрыть',
  };
  const en = {
    kicker: 'The yard book',
    title: 'Statistics',
    close: 'Close statistics',
    walletLabel: 'Yard rubles',
    walletNote: 'In-game money. It cannot be cashed out — only spent on new tables and self-respect.',
    games: 'Games', wins: 'Wins', losses: 'Losses', streak: 'Streak', streakHint: 'now / best',
    pagonTitle: 'Pagons', pagonModes: (hung: number, got: number) => `${hung} hung · ${got} received`,
    durakLine: (games: number, wins: number) => `Durak: ${games} games · ${wins} wins`,
    pokerLine: (games: number, wins: number) => `Hold’em: ${games} tournaments · ${wins} wins`,
    achKicker: 'Rewards', achTitle: 'Achievements', achCount: (done: number, total: number) => `${done} of ${total}`,
    tiers: { common: 'Yard', rare: 'Rare', epic: 'Epic', legendary: 'Legendary' },
    unlocked: 'Unlocked', unlockedOn: (date: string) => `Unlocked ${date}`, reward: 'reward',
    inProgress: 'In progress', locked: 'Not earned yet',
    localOnly: 'Your progress is stored on this device only.',
    done: 'Close',
  };
  const S = $derived(app.language === 'ru' ? ru : en);

  function fmt(value: number) {
    return new Intl.NumberFormat(app.language === 'ru' ? 'ru-RU' : 'en-US').format(value);
  }
  function formatDate(iso: string | undefined): string {
    if (!iso) return '';
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return '';
    try {
      return new Intl.DateTimeFormat(app.language === 'ru' ? 'ru-RU' : 'en-US', { day: 'numeric', month: 'short', year: 'numeric' }).format(date);
    } catch {
      return '';
    }
  }
  function close() {
    app.closeProfile();
    playSound('click');
  }
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && app.profileOpen) close(); }} />

{#if app.profileOpen}
  <div class="overlay profile-overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) close(); }}>
    <div class="modal-card profile-card" role="dialog" aria-modal="true" aria-labelledby="profile-title">
      <div class="modal-head profile-head">
        <div>
          <div class="eyebrow">{S.kicker}</div>
          <h2 class="modal-title" id="profile-title">{S.title}</h2>
        </div>
        <button class="modal-close" type="button" onclick={close} aria-label={S.close}><Icon name="close" size={19} /></button>
      </div>

      <div class="profile-body">
        <section class="wallet-card">
          <div class="wallet-coin" aria-hidden="true"><span>₽</span></div>
          <div class="wallet-main">
            <span class="wallet-label">{S.walletLabel}</span>
            <strong>{fmt(profile.coins)} <small>₽</small></strong>
            <p>{S.walletNote}</p>
          </div>
          <div class="wallet-shine" aria-hidden="true"></div>
        </section>

        <div class="profile-stats">
          <div class="p-stat"><span>{S.games}</span><b>{fmt(profile.games)}</b></div>
          <div class="p-stat win"><span>{S.wins}</span><b>{fmt(profile.wins)}</b></div>
          <div class="p-stat lose"><span>{S.losses}</span><b>{fmt(profile.losses)}</b></div>
          <div class="p-stat"><span>{S.streak}</span><b>{fmt(profile.currentStreak)} <small>/ {fmt(profile.bestStreak)}</small></b><em>{S.streakHint}</em></div>
        </div>

        <div class="profile-lines">
          <div class="line-chip"><Icon name="cards" size={15} /><span>{S.durakLine(profile.durakGames, profile.durakWins)}</span></div>
          <div class="line-chip"><Icon name="chip" size={15} /><span>{S.pokerLine(profile.pokerGames, profile.pokerWins)}</span></div>
          <div class="line-chip pagon-line"><span class="pagon-six">6</span><span><b>{S.pagonTitle}:</b> {S.pagonModes(profile.pagonWins, profile.pagonAgainst)}</span></div>
        </div>

        <section class="ach-section">
          <div class="ach-head">
            <div>
              <span class="panel-kicker">{S.achKicker}</span>
              <h3>{S.achTitle}</h3>
            </div>
            <span class="ach-count">{S.achCount(profile.unlocked.length, ACHIEVEMENTS.length)}</span>
          </div>

          <div class="ach-grid">
            {#each ACHIEVEMENTS as ach}
              {@const unlocked = profile.isUnlocked(ach.id)}
              {@const date = formatDate(profile.unlockedAt[ach.id])}
              <article class="ach-card tier-{ach.tier}" class:unlocked class:locked={!unlocked}>
                <div class="ach-badge" aria-hidden="true"><AchievementIcon id={ach.id} size={56} /></div>
                <div class="ach-copy">
                  <div class="ach-title-row">
                    <h4>{ach.name[app.language]}</h4>
                    <span class="tier-tag">{S.tiers[ach.tier]}</span>
                  </div>
                  <p>{ach.description[app.language]}</p>
                  {#if unlocked}
                    <div class="ach-status done"><Icon name="check" size={13} /><span>{S.unlocked}{#if date}{' · '}{date}{/if}</span></div>
                  {:else}
                    <div class="ach-progress">
                      <div class="ach-bar" role="progressbar" aria-valuemin="0" aria-valuemax={ach.target} aria-valuenow={profile.progress(ach)}><i style={`width:${Math.max(2, profile.progressFraction(ach) * 100)}%`}></i></div>
                      <span>{fmt(profile.progress(ach))} / {fmt(ach.target)}</span>
                    </div>
                  {/if}
                </div>
                <div class="ach-reward" class:earned={unlocked}><span>₽</span><b>+{fmt(ach.reward)}</b></div>
              </article>
            {/each}
          </div>
        </section>
      </div>

      <div class="profile-foot">
        <span><Icon name="lock" size={13} /> {S.localOnly}</span>
        <button class="btn btn-primary btn-sm" type="button" onclick={close}>{S.done}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .profile-overlay { z-index: 145; padding: 14px; }
  .profile-card { width: min(1010px, 100%); max-height: 100%; padding: 23px 24px 0; display: flex; flex-direction: column; overflow: hidden; border: 1px solid rgba(244, 223, 189, 0.18); border-radius: 22px; background: radial-gradient(ellipse at 18% 0%, rgba(231, 165, 77, 0.13), transparent 40%), radial-gradient(ellipse at 88% 22%, rgba(67, 117, 90, 0.16), transparent 38%), linear-gradient(155deg, #1b231c 0%, #101511 58%, #0b100d 100%); box-shadow: 0 30px 90px rgba(0, 0, 0, 0.72), inset 0 1px 0 rgba(255, 255, 255, 0.07); }
  .profile-head { flex: 0 0 auto; margin-bottom: 12px; }
  .profile-body { flex: 1 1 auto; min-height: 0; overflow-y: auto; padding: 1px 4px 14px 1px; scrollbar-width: thin; scrollbar-color: rgba(231, 165, 77, 0.42) transparent; }
  .profile-body::-webkit-scrollbar { width: 8px; }
  .profile-body::-webkit-scrollbar-thumb { border-radius: 99px; background: rgba(231, 165, 77, 0.42); }

  .wallet-card { position: relative; display: flex; align-items: center; gap: 14px; overflow: hidden; padding: 15px 18px 15px 15px; border: 1px solid rgba(255, 207, 140, 0.28); border-radius: 15px; background: linear-gradient(122deg, rgba(124, 82, 31, 0.55) 0%, rgba(40, 32, 20, 0.75) 46%, rgba(13, 19, 15, 0.72) 100%); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08), 0 9px 24px rgba(0, 0, 0, 0.22); }
  .wallet-coin { flex: 0 0 auto; display: grid; place-items: center; width: 62px; height: 62px; border: 2px solid #e3b15b; border-radius: 50%; background: radial-gradient(circle at 35% 28%, #fff0c0 0%, #f2c161 42%, #b77a29 100%); color: #624015; font-family: Georgia, 'Times New Roman', serif; font-size: 34px; font-weight: 700; line-height: 1; box-shadow: inset 0 0 0 4px rgba(118, 77, 25, 0.22), 0 6px 15px rgba(0, 0, 0, 0.35); }
  .wallet-coin span { transform: translateY(-2px); }
  .wallet-main { min-width: 0; flex: 1; display: flex; flex-direction: column; gap: 2px; }
  .wallet-label { color: #d8b27b; font-family: var(--font-label); font-size: 10px; font-weight: 600; letter-spacing: 0.15em; text-transform: uppercase; line-height: 1.2; }
  .wallet-main strong { color: #ffe2ab; font-family: var(--font-display); font-size: clamp(30px, 4vw, 41px); font-weight: 400; line-height: 1.03; text-shadow: 0 0 24px rgba(231, 165, 77, 0.22); }
  .wallet-main strong small { margin-left: 3px; font-family: var(--font-label); font-size: 18px; opacity: 0.7; }
  .wallet-main p { margin-top: 2px; color: #a79e8d; font-size: 10.5px; line-height: 1.4; }
  .wallet-shine { position: absolute; right: -30px; top: -60px; width: 230px; height: 230px; border-radius: 50%; background: radial-gradient(circle, rgba(255, 204, 125, 0.18) 0%, transparent 65%); pointer-events: none; }

  .profile-stats { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 7px; margin-top: 11px; }
  .p-stat { display: flex; flex-direction: column; gap: 2px; padding: 9px 11px 8px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 11px; background: rgba(5, 9, 7, 0.34); }
  .p-stat span { color: #9d9483; font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.13em; text-transform: uppercase; line-height: 1.2; }
  .p-stat b { color: #f4e2c7; font-family: var(--font-display); font-size: clamp(23px, 2.6vw, 30px); font-weight: 400; line-height: 1.05; }
  .p-stat b small { color: #a2937b; font-family: var(--font-label); font-size: 12px; font-weight: 500; }
  .p-stat em { color: #7f7769; font-family: var(--font-label); font-size: 8px; font-style: normal; letter-spacing: 0.03em; line-height: 1.2; }
  .p-stat.win b { color: #d8c590; }
  .p-stat.lose b { color: #d8a596; }

  .profile-lines { display: flex; flex-wrap: wrap; gap: 5px 7px; margin-top: 9px; }
  .line-chip { display: inline-flex; align-items: center; gap: 6px; padding: 5px 9px; border: 1px solid rgba(244, 223, 189, 0.09); border-radius: 99px; background: rgba(5, 9, 7, 0.27); color: #b6ac99; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.025em; line-height: 1.3; }
  .line-chip :global(svg) { color: var(--amber); opacity: 0.8; }
  .pagon-line { color: #ddb29d; border-color: rgba(204, 119, 95, 0.22); background: rgba(78, 35, 29, 0.24); }
  .pagon-line b { color: #e5b298; font-weight: 650; }
  .pagon-six { display: inline-grid; place-items: center; width: 17px; height: 17px; border: 1px solid rgba(231, 148, 123, 0.55); border-radius: 50%; color: #f4c2ae; font-family: Georgia, 'Times New Roman', serif; font-size: 12px; font-weight: 700; line-height: 1; }

  .ach-section { margin-top: 15px; }
  .ach-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 12px; margin-bottom: 8px; }
  .ach-head h3 { color: #f4e8d4; font-family: var(--font-display); font-size: 25px; font-weight: 400; line-height: 1.1; }
  .ach-count { padding: 4px 10px; border: 1px solid rgba(231, 165, 77, 0.24); border-radius: 99px; color: #c9b38d; font-family: var(--font-label); font-size: 10px; font-weight: 500; letter-spacing: 0.06em; white-space: nowrap; }
  .ach-count b { color: #ffd18c; font-size: 13px; font-weight: 600; }
  .ach-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 7px; }
  .ach-card { --tier: #9cb0a2; --tier-soft: rgba(156, 176, 162, 0.13); position: relative; display: flex; align-items: flex-start; gap: 10px; min-height: 112px; padding: 11px 10px 10px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 13px; background: linear-gradient(140deg, var(--tier-soft), transparent 45%), rgba(5, 9, 7, 0.35); transition: border-color 0.2s ease, background 0.2s ease; }
  .ach-card.tier-common { --tier: #a7b7a7; --tier-soft: rgba(167, 183, 167, 0.12); }
  .ach-card.tier-rare { --tier: #77a9d2; --tier-soft: rgba(119, 169, 210, 0.13); }
  .ach-card.tier-epic { --tier: #c695e0; --tier-soft: rgba(198, 149, 224, 0.13); }
  .ach-card.tier-legendary { --tier: #f2bf6c; --tier-soft: rgba(242, 191, 108, 0.14); }
  .ach-card.unlocked { border-color: color-mix(in srgb, var(--tier) 45%, transparent); background: linear-gradient(140deg, var(--tier-soft), transparent 58%), rgba(8, 13, 10, 0.55); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.04), 0 5px 16px rgba(0, 0, 0, 0.14); }
  .ach-card.locked { background: rgba(5, 9, 7, 0.23); }
  .ach-badge { flex: 0 0 auto; display: grid; place-items: center; width: 63px; height: 63px; border: 1px solid color-mix(in srgb, var(--tier) 52%, transparent); border-radius: 50%; background: radial-gradient(circle at 35% 26%, color-mix(in srgb, var(--tier) 25%, #1a241e), #101812 74%); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.12), 0 5px 13px rgba(0, 0, 0, 0.3); }
  .ach-card.unlocked .ach-badge { box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 5px 15px rgba(0, 0, 0, 0.32), 0 0 22px color-mix(in srgb, var(--tier) 17%, transparent); }
  .ach-card.locked .ach-badge { filter: grayscale(0.35) saturate(0.85); opacity: 0.82; }
  .ach-copy { min-width: 0; flex: 1; padding-right: 2px; }
  .ach-title-row { display: flex; align-items: baseline; flex-wrap: wrap; gap: 4px 6px; padding-right: 58px; }
  .ach-title-row h4 { color: #f0e2cc; font-family: var(--font-label); font-size: 13px; font-weight: 650; letter-spacing: 0.03em; line-height: 1.22; }
  .ach-card.locked .ach-title-row h4 { color: #c9c0b2; }
  .tier-tag { color: var(--tier); font-family: var(--font-label); font-size: 8px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; opacity: 0.9; }
  .ach-copy p { margin-top: 3px; color: #aaa190; font-size: 11px; line-height: 1.4; }
  .ach-status { display: flex; align-items: flex-start; gap: 4px; margin-top: 7px; color: var(--tier); font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.015em; line-height: 1.35; }
  .ach-status :global(svg) { flex: 0 0 auto; margin-top: 1px; }
  .ach-progress { display: flex; align-items: center; gap: 6px; margin-top: 8px; color: #8e8779; font-family: var(--font-label); font-size: 9px; font-weight: 500; white-space: nowrap; }
  .ach-bar { flex: 1; min-width: 20px; height: 5px; overflow: hidden; border-radius: 99px; background: rgba(244, 223, 189, 0.12); }
  .ach-bar i { display: block; height: 100%; border-radius: inherit; background: linear-gradient(90deg, color-mix(in srgb, var(--tier) 62%, #7f6b48), var(--tier)); opacity: 0.8; }
  .ach-reward { position: absolute; right: 9px; top: 9px; display: inline-flex; align-items: baseline; gap: 2px; color: #d9b77f; font-family: var(--font-label); font-size: 10px; font-weight: 600; line-height: 1.1; white-space: nowrap; }
  .ach-reward span { font-family: Georgia, 'Times New Roman', serif; font-size: 12px; opacity: 0.75; }
  .ach-reward.earned { color: #f6d38f; }

  .profile-foot { flex: 0 0 auto; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 0 13px; border-top: 1px solid rgba(244, 223, 189, 0.09); }
  .profile-foot > span { display: inline-flex; align-items: center; gap: 5px; color: #918a7c; font-size: 10px; line-height: 1.3; }
  .profile-foot > span :global(svg) { color: #9aaf9b; opacity: 0.8; }
  .profile-foot .btn { min-height: 38px; padding: 0 22px; }

  @media (max-width: 760px) {
    .ach-grid { grid-template-columns: 1fr; }
    .ach-title-row { padding-right: 62px; }
  }
  @media (max-width: 640px) {
    .profile-overlay { padding: 8px; align-items: flex-end; }
    .profile-card { width: 100%; max-height: 100%; padding: 18px 13px 0; border-radius: 19px; }
    .profile-head { margin-bottom: 9px; }
    .profile-body { padding-right: 1px; padding-bottom: 10px; }
    .wallet-card { padding: 11px 11px 11px 10px; gap: 10px; border-radius: 12px; }
    .wallet-coin { width: 49px; height: 49px; font-size: 27px; }
    .wallet-label { font-size: 8.5px; letter-spacing: 0.1em; }
    .wallet-main strong { font-size: 31px; }
    .wallet-main p { font-size: 9.5px; }
    .profile-stats { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 5px; margin-top: 8px; }
    .p-stat { padding: 7px 9px 6px; }
    .p-stat span { font-size: 8px; }
    .p-stat b { font-size: 24px; }
    .profile-lines { gap: 4px; margin-top: 7px; }
    .line-chip { padding: 4px 8px; font-size: 8.5px; gap: 4px; }
    .line-chip :global(svg) { width: 12px; height: 12px; }
    .ach-section { margin-top: 11px; }
    .ach-head { margin-bottom: 6px; }
    .ach-head h3 { font-size: 22px; }
    .ach-grid { gap: 5px; }
    .ach-card { min-height: 98px; gap: 8px; padding: 9px 8px 8px; border-radius: 11px; }
    .ach-badge { width: 51px; height: 51px; }
    .ach-badge :global(svg) { width: 45px; height: 45px; }
    .ach-title-row { gap: 3px 5px; padding-right: 57px; }
    .ach-title-row h4 { font-size: 11.5px; }
    .tier-tag { font-size: 7px; }
    .ach-copy p { font-size: 9.5px; line-height: 1.38; }
    .ach-status { font-size: 8px; margin-top: 5px; gap: 3px; }
    .ach-progress { font-size: 8px; margin-top: 6px; gap: 5px; }
    .ach-reward { top: 8px; right: 8px; font-size: 9.5px; }
    .profile-foot { padding: 8px 0 calc(8px + var(--safe-bottom)); gap: 8px; }
    .profile-foot > span { font-size: 8.5px; max-width: 230px; }
    .profile-foot .btn { min-height: 36px; padding: 0 16px; font-size: 10.5px; }
  }
  @media (max-height: 650px) and (min-width: 641px) {
    .profile-card { padding-top: 17px; }
    .profile-head { margin-bottom: 8px; }
    .wallet-card { padding-top: 10px; padding-bottom: 10px; }
    .wallet-coin { width: 50px; height: 50px; font-size: 28px; }
    .wallet-main strong { font-size: 31px; }
    .profile-stats { margin-top: 7px; }
    .p-stat { padding-top: 6px; padding-bottom: 6px; }
    .p-stat b { font-size: 22px; }
    .ach-section { margin-top: 10px; }
    .ach-head h3 { font-size: 21px; }
    .ach-card { min-height: 94px; padding-top: 8px; padding-bottom: 8px; }
    .ach-badge { width: 50px; height: 50px; }
    .ach-badge :global(svg) { width: 45px; height: 45px; }
    .profile-foot { padding-top: 7px; padding-bottom: 8px; }
  }
</style>
