import { useState, useCallback } from 'react'
import {
  isConnected as checkFreighterConnected,
  getAddress,
  signTransaction as freighterSign,
} from '@stellar/freighter-api'

export function useStellarWallet() {
  const [publicKey, setPublicKey] = useState<string | null>(null)
  const [isConnected, setIsConnected] = useState(false)
  const [isLoading, setIsLoading] = useState(false)
  const [network, setNetwork] = useState<string>(
    process.env.NEXT_PUBLIC_STELLAR_NETWORK || 'testnet'
  )

  const connectWallet = useCallback(async () => {
    setIsLoading(true)
    try {
      const hasFreighter = await checkFreighterConnected().catch(() => false)
      if (!hasFreighter && typeof window !== 'undefined' && !window.freighter) {
        throw new Error('Freighter wallet extension not found. Please install Freighter.')
      }

      // Retrieve public address using official Freighter API with fallback
      const addressResult = await getAddress().catch(async () => {
        if (typeof window !== 'undefined' && window.freighter?.getPublicKey) {
          return { address: await window.freighter.getPublicKey(), error: undefined }
        }
        throw new Error('Unable to get address from Freighter')
      })

      if (addressResult.error) {
        throw new Error(addressResult.error)
      }

      setPublicKey(addressResult.address)
      setIsConnected(true)
      return addressResult.address
    } catch (error) {
      console.error('Failed to connect wallet:', error)
      throw error
    } finally {
      setIsLoading(false)
    }
  }, [])

  const disconnectWallet = useCallback(() => {
    setPublicKey(null)
    setIsConnected(false)
  }, [])

  const signTransaction = useCallback(
    async (xdr: string, opts?: { networkPassphrase?: string }) => {
      if (!isConnected) {
        throw new Error('Wallet not connected')
      }

      try {
        const passphrase =
          opts?.networkPassphrase ||
          (network === 'testnet'
            ? 'Test SDF Network ; September 2015'
            : 'Public Global Stellar Network ; September 2015')

        const signResult = await freighterSign(xdr, {
          networkPassphrase: passphrase,
        }).catch(async () => {
          if (typeof window !== 'undefined' && window.freighter?.signTransaction) {
            return { signedTxXdr: await window.freighter.signTransaction(xdr), error: undefined }
          }
          throw new Error('Freighter signTransaction failed')
        })

        if (typeof signResult === 'string') {
          return signResult
        }
        if (signResult && 'error' in signResult && signResult.error) {
          throw new Error(signResult.error)
        }
        return signResult.signedTxXdr || xdr
      } catch (error) {
        console.error('Failed to sign transaction:', error)
        throw error
      }
    },
    [isConnected, network]
  )

  return {
    publicKey,
    isConnected,
    isLoading,
    network,
    setNetwork,
    connectWallet,
    disconnectWallet,
    signTransaction,
  }
}

// Global ambient type declaration for backwards compatibility
declare global {
  interface Window {
    freighter?: {
      isConnected: () => Promise<boolean>
      getPublicKey: () => Promise<string>
      signTransaction: (xdr: string, opts?: any) => Promise<string>
    }
  }
}
