import { describe, it, expect } from 'vitest'
import { truncateAddress, formatStroopsToXlm, formatBytes, cn } from '../lib/utils'

describe('frontend utils', () => {
  describe('cn', () => {
    it('merges class names and handles conditionals', () => {
      expect(cn('btn', true && 'btn-primary', false && 'btn-disabled')).toBe('btn btn-primary')
    })
  })

  describe('truncateAddress', () => {
    it('truncates standard 56-char Stellar address', () => {
      const addr = 'GBVKI23OQZCANDUZ5OLFPWM5BZPJZXKYS6OWYOI4BJKZKV4TZOT4OX5'
      expect(truncateAddress(addr)).toBe('GBVKI2...4OX5')
    })

    it('returns empty string for null or empty input', () => {
      expect(truncateAddress(null)).toBe('')
      expect(truncateAddress('')).toBe('')
    })

    it('returns original string if shorter than start + end', () => {
      expect(truncateAddress('SHORT')).toBe('SHORT')
    })
  })

  describe('formatStroopsToXlm', () => {
    it('converts 10_000_000 stroops to 1 XLM', () => {
      expect(formatStroopsToXlm(10_000_000)).toBe('1 XLM')
    })

    it('converts large amounts correctly', () => {
      expect(formatStroopsToXlm(50_000_000_000)).toBe('5,000 XLM')
    })

    it('handles zero or invalid amounts', () => {
      expect(formatStroopsToXlm(0)).toBe('0 XLM')
      expect(formatStroopsToXlm('invalid')).toBe('0 XLM')
    })
  })

  describe('formatBytes', () => {
    it('formats bytes, kilobytes, and megabytes', () => {
      expect(formatBytes(0)).toBe('0 B')
      expect(formatBytes(1024)).toBe('1.0 KB')
      expect(formatBytes(1048576)).toBe('1.0 MB')
    })
  })
})
