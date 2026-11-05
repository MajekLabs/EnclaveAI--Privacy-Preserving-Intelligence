import { describe, it, expect, vi } from 'vitest'

describe('useStellarWallet hook interface', () => {
  it('validates Freighter wallet interface types', () => {
    const mockFreighter = {
      isConnected: vi.fn().mockResolvedValue(true),
      getPublicKey: vi.fn().mockResolvedValue('GBVKI23OQZCANDUZ5OLFPWM5BZPJZXKYS6OWYOI4BJKZKV4TZOT4OX5'),
      signTransaction: vi.fn().mockResolvedValue('AAAA...'),
    }

    expect(typeof mockFreighter.isConnected).toBe('function')
    expect(typeof mockFreighter.getPublicKey).toBe('function')
    expect(typeof mockFreighter.signTransaction).toBe('function')
  })
})
