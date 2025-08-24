import React, { useState } from 'react'

export function UploadCard({ onSubmit }: { onSubmit: (v: any) => void }) {
  const [title, setTitle] = useState("")
  const [desc, setDesc] = useState("")
  const [tags, setTags] = useState("")
  const [price, setPrice] = useState(0.1) // ICP

  return (
    <div className="card p-6">
      <h2 className="text-lg font-medium mb-4">New Content</h2>
      <div className="grid gap-3">
        <input className="input" placeholder="Title" value={title} onChange={e=>setTitle(e.target.value)} />
        <textarea className="input" placeholder="Description" value={desc} onChange={e=>setDesc(e.target.value)} />
        <input className="input" placeholder="Tags (comma)" value={tags} onChange={e=>setTags(e.target.value)} />
        <div className="flex items-center gap-3">
          <label className="text-sm opacity-70">Personal License</label>
          <input type="number" step="0.01" className="input w-28" value={price} onChange={e=>setPrice(parseFloat(e.target.value))} />
          <span className="text-sm opacity-70">ICP</span>
        </div>
        <button onClick={() => onSubmit({ title, desc, tags: tags.split(",").map(t=>t.trim()), price })}
          className="btn">Register</button>
      </div>
    </div>
  )
}
