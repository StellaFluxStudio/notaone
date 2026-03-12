import React from 'react'

export function SettingField({
  icon,
  label,
  value,
  onChange,
  placeholder,
  type = 'text',
}: {
  icon: React.ReactNode
  label: string
  value: string
  onChange: (v: string) => void
  placeholder: string
  type?: string
}) {
  return (
    <div>
      <div className="flex items-center gap-2 text-[#86868B] mb-2">
        {icon}
        <label className="text-xs font-medium uppercase tracking-wider">{label}</label>
      </div>
      <input
        type={type}
        value={value}
        onChange={e => onChange(e.target.value)}
        placeholder={placeholder}
        className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10 focus:border-black transition-all text-sm"
      />
    </div>
  )
}
