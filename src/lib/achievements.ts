export type AchievementTier = 'common' | 'rare' | 'epic' | 'legendary';
export type AchievementMetric =
  | 'hardWins'
  | 'bestStreak'
  | 'pagonWins'
  | 'wins'
  | 'pokerWins'
  | 'durakGames'
  | 'losses'
  | 'bigHardWins'
  | 'pokerAllInWins'
  | 'maxCoins';

export interface AchievementDef {
  id: string;
  tier: AchievementTier;
  metric: AchievementMetric;
  target: number;
  reward: number;
  name: { ru: string; en: string };
  description: { ru: string; en: string };
}

/**
 * Yard achievements. Thresholds are deliberately high: ten wins over the
 * Master just get you a bag of seeds, thirty get the cigarettes.
 */
export const ACHIEVEMENTS: AchievementDef[] = [
  {
    id: 'seed_pack',
    tier: 'common',
    metric: 'hardWins',
    target: 10,
    reward: 700,
    name: { ru: 'Пачка семок', en: 'Bag of Seeds' },
    description: {
      ru: 'Победить в 10 партиях, где за столом был «Мастер».',
      en: 'Win 10 games with the Master bot at your table.',
    },
  },
  {
    id: 'cig_pack',
    tier: 'rare',
    metric: 'hardWins',
    target: 30,
    reward: 2000,
    name: { ru: 'Пачка сигарет', en: 'Pack of Cigarettes' },
    description: {
      ru: 'Победить в 30 партиях, где за столом был «Мастер».',
      en: 'Win 30 games with the Master bot at your table.',
    },
  },
  {
    id: 'beer_bottle',
    tier: 'rare',
    metric: 'bestStreak',
    target: 7,
    reward: 1200,
    name: { ru: 'Бутылка пива', en: 'Bottle of Beer' },
    description: {
      ru: 'Выиграть 7 партий подряд. Без права на ошибку.',
      en: 'Win 7 games in a row. No room for a mistake.',
    },
  },
  {
    id: 'pagon_slinger',
    tier: 'rare',
    metric: 'pagonWins',
    target: 3,
    reward: 1500,
    name: { ru: 'Пагонщик', en: 'Pagon Slinger' },
    description: {
      ru: 'Завершить 3 победные партии в Дураке последней шестёркой.',
      en: 'Finish 3 winning Durak games with a six as your last card.',
    },
  },
  {
    id: 'pagon_legend',
    tier: 'legendary',
    metric: 'pagonWins',
    target: 10,
    reward: 5000,
    name: { ru: 'Легенда пагона', en: 'Pagon Legend' },
    description: {
      ru: 'Повесить пагон 10 раз. Слава о тебе пойдёт по дворам.',
      en: 'Hang a pagon 10 times. The whole yard will know your name.',
    },
  },
  {
    id: 'yard_king',
    tier: 'legendary',
    metric: 'wins',
    target: 100,
    reward: 10000,
    name: { ru: 'Король двора', en: 'Yard King' },
    description: {
      ru: 'Выиграть 100 партий в любую игру.',
      en: 'Win 100 games across both card games.',
    },
  },
  {
    id: 'poker_ace',
    tier: 'epic',
    metric: 'pokerWins',
    target: 15,
    reward: 2500,
    name: { ru: 'Покерное чутьё', en: 'Poker Instinct' },
    description: {
      ru: 'Выиграть 15 турниров по техасскому холдему.',
      en: 'Win 15 Texas Hold’em tournaments.',
    },
  },
  {
    id: 'durak_veteran',
    tier: 'rare',
    metric: 'durakGames',
    target: 100,
    reward: 2500,
    name: { ru: 'Старожил подъезда', en: 'Stairwell Veteran' },
    description: {
      ru: 'Сыграть 100 партий в Дурака. Любой исход.',
      en: 'Play 100 Durak games. Any result counts.',
    },
  },
  {
    id: 'fool_royalty',
    tier: 'common',
    metric: 'losses',
    target: 25,
    reward: 500,
    name: { ru: 'Почётный дурак', en: 'Fool Emeritus' },
    description: {
      ru: 'Остаться в дураках 25 раз и не сломаться.',
      en: 'Be left as the fool 25 times and live to tell the tale.',
    },
  },
  {
    id: 'table_general',
    tier: 'epic',
    metric: 'bigHardWins',
    target: 5,
    reward: 3500,
    name: { ru: 'Генерал стола', en: 'Table General' },
    description: {
      ru: 'Выиграть 5 партий, где 4+ игрока и минимум двое из них — «Мастера».',
      en: 'Win 5 games with 4+ players and at least two Masters at the table.',
    },
  },
  {
    id: 'all_in',
    tier: 'epic',
    metric: 'pokerAllInWins',
    target: 1,
    reward: 3000,
    name: { ru: 'Всё или ничего', en: 'All or Nothing' },
    description: {
      ru: 'Выиграть турнир по холдему, хотя бы раз сходив ва-банк.',
      en: 'Win a Hold’em tournament after going all-in at least once.',
    },
  },
  {
    id: 'yard_oligarch',
    tier: 'legendary',
    metric: 'maxCoins',
    target: 25000,
    reward: 7500,
    name: { ru: 'Дворовый олигарх', en: 'Yard Oligarch' },
    description: {
      ru: 'Накопить 25 000 дворовых рублей. Только игровых, без обмана.',
      en: 'Accumulate 25,000 yard rubles. In-game ones only, no cheating.',
    },
  },
];

export const ACHIEVEMENT_BY_ID: Record<string, AchievementDef> = Object.fromEntries(
  ACHIEVEMENTS.map((a) => [a.id, a]),
);

export function achievementText(def: AchievementDef, lang: 'ru' | 'en') {
  return { name: def.name[lang], description: def.description[lang] };
}
