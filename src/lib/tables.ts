import windowsill from '../assets/tables/windowsill.jpg';
import stairs from '../assets/tables/stairs.jpg';
import floor from '../assets/tables/floor.jpg';
import green from '../assets/tables/green.jpg';

export type TableName = 'windowsill' | 'stairs' | 'floor' | 'green';
export type TableTheme = 'random' | TableName;

/** Random always picks one of the yard tables; green felt is a manual-only classic. */
export const RANDOM_TABLE_NAMES: readonly TableName[] = ['windowsill', 'stairs', 'floor'];
/** All manual choices, in Settings order (Random is prepended there). */
export const TABLE_NAMES: TableName[] = [...RANDOM_TABLE_NAMES, 'green'];
export const TABLE_IMAGES: Record<TableName, string> = { windowsill, stairs, floor, green };

export function isTableName(value: unknown): value is TableName {
  return value === 'windowsill' || value === 'stairs' || value === 'floor' || value === 'green';
}

export function randomTableName(exclude?: TableName | null): TableName {
  const pool = exclude ? RANDOM_TABLE_NAMES.filter((t) => t !== exclude) : [...RANDOM_TABLE_NAMES];
  return pool[Math.floor(Math.random() * pool.length)] ?? 'windowsill';
}
