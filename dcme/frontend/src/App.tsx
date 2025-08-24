import React from 'react'
import { UploadCard } from './components/UploadCard'

export default function App() {
  return (
    <div className="min-h-screen">
      <header className="max-w-5xl mx-auto px-4 py-6 flex items-center justify-between">
        <h1 className="text-xl font-semibold tracking-tight">DCME</h1>
        <button className="btn">Connect Wallet</button>
      </header>

      <main className="max-w-5xl mx-auto px-4 pb-24 grid gap-6">
        <div className="card p-6">
          <h2 className="text-lg font-medium mb-4">Welcome</h2>
          <p className="text-sm opacity-80">Register content, set royalties, and let smart contracts handle payments.</p>
        </div>

        <UploadCard onSubmit={(v) => alert(JSON.stringify(v, null, 2))} />
      </main>
    </div>
  )
}
