import React from 'react'

export function NavItem({
  active,
  icon,
  onClick,
}: {
  active?: boolean
  icon: React.ReactNode
  onClick?: () => void
}) {
  return (
    <button
      onClick={onClick}
      className={`w-12 h-12 rounded-xl flex items-center justify-center transition-all duration-300 cursor-pointer ${
        active
          ? 'bg-white shadow-[0_2px_10px_rgba(0,0,0,0.04)] text-black border border-[#E8E8ED]'
          : 'text-[#86868B] hover:bg-black/5 hover:text-black'
      }`}
    >
      {icon}
    </button>
  )
}
