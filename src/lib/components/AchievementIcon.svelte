<script lang="ts">
  let { id, size = 52 }: { id: string; size?: number } = $props();
</script>

<svg class="ach-icon" width={size} height={size} viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
  {#if id === 'seed_pack'}
    <!-- a paper bag of sunflower seeds -->
    <g stroke="#8f6031" stroke-width="2.2" stroke-linejoin="round">
      <path d="M13 19 L26 10 L39 15 L32 29 Z" fill="#e1bd82"/>
      <path d="M13 19 L20 32 L45 38 L51 30 L39 15 Z" fill="#f2d8a7"/>
      <path d="M20 32 L18 51 Q34 59 50 43 L51 30 Z" fill="#ecd0a0"/>
      <path d="M18 51 Q34 44 50 43" fill="none" stroke="#b84234" stroke-width="3"/>
    </g>
    <g fill="#3d2a18">
      <ellipse cx="20" cy="41" rx="4.2" ry="2.4" transform="rotate(-35 20 41)"/>
      <ellipse cx="27" cy="36" rx="4.2" ry="2.4" transform="rotate(-20 27 36)"/>
      <ellipse cx="23" cy="50" rx="4.2" ry="2.4" transform="rotate(-50 23 50)"/>
      <ellipse cx="31" cy="48" rx="4.2" ry="2.4" transform="rotate(-30 31 48)"/>
      <ellipse cx="48" cy="52" rx="4" ry="2.2" transform="rotate(-28 48 52)"/>
      <ellipse cx="55" cy="45" rx="4" ry="2.2" transform="rotate(22 55 45)"/>
      <ellipse cx="56" cy="54" rx="3.6" ry="2" transform="rotate(-12 56 54)"/>
    </g>
    <path d="M25 38 L29 44 M31 34 L35 40 M49 47 L52 52" stroke="#f9e8c7" stroke-width="1.1" opacity="0.65"/>
  {:else if id === 'cig_pack'}
    <!-- a pack of cigarettes and two cigarettes -->
    <g stroke="#8c7d68" stroke-width="2" stroke-linejoin="round">
      <rect x="10" y="17" width="29" height="36" rx="4" fill="#e9e0d2"/>
      <rect x="10" y="27" width="29" height="9" fill="#b33d32"/>
      <path d="M10 21 H39" stroke="#c9a56b" stroke-width="3"/>
      <path d="M16 38 L27 36 M17 43 L25 41.5" stroke="#c8b49a" stroke-width="1.5"/>
      <g transform="rotate(20 43 29)">
        <rect x="38" y="14" width="8" height="31" rx="2.2" fill="#fbf4e4"/>
        <rect x="38" y="36" width="8" height="9" rx="2" fill="#d79d54"/>
        <path d="M40 18 V36" stroke="#d9cdb6" stroke-width="1.2"/>
      </g>
      <g transform="rotate(34 48 29)">
        <rect x="46" y="16" width="7" height="27" rx="2" fill="#f8eedb"/>
        <rect x="46" y="34" width="7" height="9" rx="1.8" fill="#ce9450"/>
      </g>
    </g>
    <circle cx="22" cy="31.5" r="4.2" fill="#f1d8b4" stroke="#8c4a39" stroke-width="1.5"/>
    <path d="M20 31.5 L24 31.5" stroke="#8c4a39" stroke-width="1.5"/>
  {:else if id === 'beer_bottle'}
    <!-- a brown beer bottle -->
    <g stroke="#4a2a12" stroke-width="2.2" stroke-linejoin="round">
      <path d="M27 7 H37 V14 Q37 18 43 23 Q47 27 47 35 V50 Q47 57 39 57 H25 Q17 57 17 50 V35 Q17 27 21 23 Q27 18 27 14 Z" fill="#80501f"/>
      <path d="M26 7 H38 V11 H26 Z" fill="#d6a656"/>
      <path d="M21 35 H43 V46 H21 Z" fill="#f3e2bb" stroke="#b28e5d" stroke-width="1.6"/>
    </g>
    <path d="M21 26 Q24 24 23 18" stroke="#e3ab6b" stroke-width="2.4" stroke-linecap="round" opacity="0.75"/>
    <path d="M27 39 L32 38 L37 39 L35 44 L32 42 L29 44 Z" fill="#6c8f68"/>
    <circle cx="32" cy="13" r="2.6" fill="#f6cb7b" stroke="#7c5b25" stroke-width="1.2"/>
  {:else if id === 'pagon_slinger'}
    <!-- red stamp: a six inside a round seal -->
    <circle cx="32" cy="32" r="25" fill="#7e2c25" stroke="#d1856d" stroke-width="2.6" stroke-dasharray="4 3"/>
    <circle cx="32" cy="32" r="20" fill="none" stroke="#f1b39b" stroke-width="1.4" opacity="0.6"/>
    <text x="32" y="45.5" text-anchor="middle" font-family="Georgia, 'Times New Roman', serif" font-weight="700" font-size="40" fill="#ffd9bd">6</text>
    <path d="M47 15 L53 9 M50 20 L57 15" stroke="#ffd9bd" stroke-width="2.4" stroke-linecap="round" opacity="0.75"/>
  {:else if id === 'pagon_legend'}
    <!-- golden six with a crown -->
    <g fill="#e6b55e" stroke="#f8d18d" stroke-width="1.4" stroke-linejoin="round">
      <path d="M18 23 L17 10 L26 16 L32 7 L38 16 L47 10 L46 23 Z"/>
      <circle cx="17" cy="9" r="2.2"/><circle cx="32" cy="6" r="2.2"/><circle cx="47" cy="9" r="2.2"/>
    </g>
    <circle cx="32" cy="38" r="22" fill="#3b2917" stroke="#dba955" stroke-width="2.4"/>
    <text x="32" y="52" text-anchor="middle" font-family="Georgia, 'Times New Roman', serif" font-weight="700" font-size="38" fill="#ffd78a">6</text>
    <g fill="#f8cf8b">
      <path d="M8 39 L3 39 M8 33 L4 31 M56 39 L61 39 M56 33 L60 31" stroke="#f8cf8b" stroke-width="2" stroke-linecap="round"/>
      <circle cx="51" cy="48" r="1.7"/><circle cx="11" cy="49" r="1.4"/>
    </g>
  {:else if id === 'yard_king'}
    <!-- crown over an ace of spades -->
    <g transform="rotate(-7 32 37)">
      <rect x="17" y="21" width="30" height="38" rx="4.5" fill="#f6e7ce" stroke="#c6a06c" stroke-width="2"/>
      <path d="M32 27 C27 33 21 39 23 45 C25 50 30 48 32 44 C34 48 39 50 41 45 C43 39 37 33 32 27 Z" fill="#14261f"/>
      <path d="M30 44 Q32 49 27 53 H37 Q32 49 34 44 Z" fill="#14261f"/>
    </g>
    <g fill="#f0bd63" stroke="#fbe0a4" stroke-width="1.2" stroke-linejoin="round">
      <path d="M15 20 L13 7 L23 13 L32 4 L41 13 L51 7 L49 20 Z"/>
      <circle cx="13" cy="6" r="2"/><circle cx="32" cy="3" r="2"/><circle cx="51" cy="6" r="2"/>
    </g>
  {:else if id === 'poker_ace'}
    <!-- two poker cards and a chip -->
    <g transform="rotate(-13 25 30)">
      <rect x="11" y="13" width="24" height="34" rx="4" fill="#f7ead2" stroke="#c8a26c" stroke-width="2"/>
      <path d="M23 21 C19 27 15 31 17 36 C18.5 39 22 38 23 35 C24 38 27.5 39 29 36 C31 31 27 27 23 21 Z" fill="#b83d32"/>
    </g>
    <g transform="rotate(8 39 29)">
      <rect x="28" y="13" width="25" height="35" rx="4" fill="#fff5e1" stroke="#c8a26c" stroke-width="2"/>
      <path d="M40.5 20 C36 26 30 32 32.5 37 C34.5 40.5 38.5 39 40.5 35.5 C42.5 39 46.5 40.5 48.5 37 C51 32 45 26 40.5 20 Z" fill="#14261f"/>
    </g>
    <g stroke="#f3d28d" stroke-width="1.5">
      <circle cx="21" cy="49" r="9" fill="#c0483c"/>
      <circle cx="21" cy="49" r="5.6" fill="#f4d7aa"/>
      <path d="M21 43.5 V54.5 M15.6 49 H26.4" opacity="0.55"/>
    </g>
  {:else if id === 'durak_veteran'}
    <!-- an old yard bench with a card left on it -->
    <g stroke="#5b3b21" stroke-width="2.2" stroke-linejoin="round">
      <rect x="6" y="22" width="52" height="7" rx="2.5" fill="#b37b48"/>
      <rect x="6" y="31" width="52" height="7" rx="2.5" fill="#9a6439"/>
      <rect x="6" y="40" width="52" height="9" rx="3" fill="#bc8652"/>
      <path d="M11 49 V58 M53 49 V58 M8 45 H56" stroke="#80522d" stroke-width="4" stroke-linecap="round"/>
      <path d="M10 18 Q17 14 23 19 M42 18 Q48 14 54 19" stroke="#d5ad76" stroke-width="2" opacity="0.65"/>
    </g>
    <g transform="rotate(8 43 28)">
      <rect x="37" y="18" width="14" height="20" rx="2.3" fill="#f5e6cf" stroke="#b6905c" stroke-width="1.4"/>
      <path d="M44 23 C42 26 39 29 40 32 C41 34 43 33 44 31 C45 33 47 34 48 32 C49 29 46 26 44 23 Z" fill="#16271f"/>
    </g>
    <path d="M17 12 Q24 5 31 11" stroke="#d8ae73" stroke-width="2" stroke-linecap="round" opacity="0.55"/>
  {:else if id === 'fool_royalty'}
    <!-- a jester cap with bells -->
    <g stroke="#4a2d44" stroke-width="2.2" stroke-linejoin="round">
      <path d="M17 43 Q13 22 24 11 Q30 25 32 14 Q36 27 43 11 Q52 22 47 43 Z" fill="#814a77"/>
      <path d="M32 14 Q33 29 32 43 Q29 38 24 43 Z" fill="#c76256"/>
      <path d="M43 11 Q39 29 39 43 Q44 38 47 43 Q52 22 43 11 Z" fill="#e3ae57"/>
    </g>
    <circle cx="24" cy="10" r="3.5" fill="#f5cc7c" stroke="#725027" stroke-width="1.4"/>
    <circle cx="32" cy="13" r="3.5" fill="#f5cc7c" stroke="#725027" stroke-width="1.4"/>
    <circle cx="43" cy="10" r="3.5" fill="#f5cc7c" stroke="#725027" stroke-width="1.4"/>
    <path d="M16 45 Q32 53 48 45 L45 55 Q32 59 19 55 Z" fill="#e4c18f" stroke="#7d5a3e" stroke-width="2"/>
    <circle cx="26" cy="51" r="1.5" fill="#7d5a3e"/><circle cx="38" cy="51" r="1.5" fill="#7d5a3e"/>
  {:else if id === 'table_general'}
    <!-- a general's epaulette with stars -->
    <g transform="rotate(-14 32 32)" stroke="#6e4c1f" stroke-width="1.8" stroke-linejoin="round">
      <rect x="6" y="24" width="52" height="17" rx="5" fill="#d6a64d"/>
      <rect x="6" y="24" width="52" height="5" rx="2.5" fill="#f1cc79"/>
      <path d="M16 24 V41 M48 24 V41" stroke="#ad7b30" stroke-width="2.2"/>
      <path d="M14 34 L50 34" stroke="#966a2f" stroke-width="1.5" opacity="0.7"/>
    </g>
    <g fill="#fbe1a0" stroke="#8a5a23" stroke-width="1.1" stroke-linejoin="round">
      <path d="M22 15 L24.4 20.4 L30.2 20.9 L25.8 24.8 L27.2 30.5 L22 27.4 L16.8 30.5 L18.2 24.8 L13.8 20.9 L19.6 20.4 Z"/>
      <path d="M41 14 L43.4 19.4 L49.2 19.9 L44.8 23.8 L46.2 29.5 L41 26.4 L35.8 29.5 L37.2 23.8 L32.8 19.9 L38.6 19.4 Z"/>
      <path d="M51 42 L52.7 46 L57 46.5 L53.7 49.3 L54.7 53.5 L51 51.2 L47.3 53.5 L48.3 49.3 L45 46.5 L49.3 46 Z"/>
    </g>
  {:else if id === 'all_in'}
    <!-- a poker chip with a fiery all-in bolt -->
    <g stroke="#7a2e23" stroke-width="2">
      <circle cx="32" cy="34" r="23" fill="#b54237"/>
      <circle cx="32" cy="34" r="17.5" fill="#efd5a8"/>
      <circle cx="32" cy="34" r="17.5" fill="none" stroke="#b54237" stroke-width="2.8" stroke-dasharray="4 4"/>
    </g>
    <path d="M35 5 L17 33 H29 L24 60 L48 27 H35 Z" fill="#ffd276" stroke="#7f4b1f" stroke-width="2.2" stroke-linejoin="round"/>
    <path d="M20 54 Q11 51 12 43 M48 19 Q55 16 54 8" stroke="#f7ce80" stroke-width="2.4" stroke-linecap="round" opacity="0.75"/>
  {:else if id === 'yard_oligarch'}
    <!-- a stack of yard rubles / gold coins -->
    <g stroke="#73501f" stroke-width="2" stroke-linejoin="round">
      <ellipse cx="23" cy="48" rx="16" ry="6" fill="#d79e3e"/>
      <path d="M7 48 V40 Q7 34 23 34 Q39 34 39 40 V48 Q39 54 23 54 Q7 54 7 48 Z" fill="#eec064"/>
      <ellipse cx="23" cy="36" rx="16" ry="6" fill="#f5d282"/>
      <path d="M7 41 Q7 47 23 47 Q39 47 39 41" fill="none" opacity="0.6"/>
      <path d="M30 50 V42 Q30 36 44 35 Q58 34 58 38 V45 Q58 50 44 51 Q30 52 30 50 Z" fill="#dba547"/>
      <ellipse cx="44" cy="37" rx="14" ry="5.2" fill="#f6d583"/>
      <ellipse cx="44" cy="37" rx="9" ry="3.2" fill="#eed09a" stroke-width="1.2"/>
    </g>
    <circle cx="26" cy="19" r="12.5" fill="#f1c569" stroke="#8b5c20" stroke-width="2.2"/>
    <circle cx="26" cy="19" r="9.3" fill="none" stroke="#fff0c0" stroke-width="1.2" opacity="0.65"/>
    <text x="26" y="25.8" text-anchor="middle" font-family="Georgia, 'Times New Roman', serif" font-weight="700" font-size="17" fill="#76501c">₽</text>
    <g fill="#ffe5a5">
      <path d="M42 14 L44 18 L48 19 L44 20 L42 24 L40 20 L36 19 L40 18 Z"/>
      <circle cx="51" cy="25" r="1.8"/><circle cx="45" cy="9" r="1.2"/>
    </g>
  {/if}
</svg>

<style>
  .ach-icon { display: block; flex: 0 0 auto; overflow: visible; }
</style>
