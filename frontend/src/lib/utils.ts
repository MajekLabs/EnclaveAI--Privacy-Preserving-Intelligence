import { type ClassValue, clsx } from "clsx"
import { twMerge } from "tailwind-merge"

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

/**
 * Truncates a Stellar public key or address (e.g. GBVK...4OX5)
 */
export function truncateAddress(address?: string | null, start = 6, end = 4): string {
  if (!address) return ''
  if (address.length <= start + end) return address
  return `${address.slice(0, start)}...${address.slice(-end)}`
}

/**
 * Formats stroops (1 XLM = 10,000,000 stroops) to XLM string
 */
export function formatStroopsToXlm(stroops: number | bigint | string): string {
  const num = typeof stroops === 'string' ? Number(stroops) : Number(stroops)
  if (isNaN(num)) return '0 XLM'
  const xlm = num / 10_000_000
  return `${xlm.toLocaleString(undefined, { maximumFractionDigits: 7 })} XLM`
}

/**
 * Formats byte count to human-readable size
 */
export function formatBytes(bytes: number): string {
  if (bytes <= 0) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(1024))
  return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`
}
