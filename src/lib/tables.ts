import windowsill from '../assets/tables/windowsill.jpg';
import stairs from '../assets/tables/stairs.jpg';
import floor from '../assets/tables/floor.jpg';

export type TableName = 'windowsill' | 'stairs' | 'floor';
export type TableTheme = 'random' | TableName;

export const TABLE_NAMES: TableName[] = ['windowsill', 'stairs', 'floor'];
export const TABLE_IMAGES: Record<TableName, string> = { windowsill, stairs, floor };

export function isTableName(value: unknown): value is TableName {
  return value === 'windowsill' || value === 'stairs' || value === 'floor';
}

export function randomTableName(exclude?: TableName | null): TableName {
  const pool = exclude ? TABLE_NAMES.filter((t) => t !== exclude) : [...TABLE_NAMES];
  return pool[Math.floor(Math.random() * pool.length)] ?? 'windowsill';
}
