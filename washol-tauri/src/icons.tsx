import { createContext, useContext } from 'react'
import {
  Sunrise, Sun, CloudSun, Sunset, MoonStar, Minus, Check, MapPin,
  ChevronDown, Bell, BellOff, X, LocateFixed, Search, Settings
} from 'lucide-react'

// Same order as washol_symbols in panel.m. A surface uses one complete family.
const fallback = [
  Sunrise, Sun, CloudSun, Sunset, MoonStar, Minus, Check, MapPin,
  ChevronDown, Bell, BellOff, X, LocateFixed, Search, Settings
]
export const Symbols = createContext<string[]>([])
const action = { minus: 5, check: 6, location: 7, expand: 8, bell: 9, muted: 10, close: 11, locate: 12, search: 13, settings: 14 }
export function Icon({ name }: { name: keyof typeof action | number }) {
  const sources = useContext(Symbols)
  const i = typeof name === 'number' ? name : action[name]
  const Fallback = fallback[i]
  if (sources.length !== fallback.length) return <Fallback className="icon" aria-hidden="true" />
  const url = 'url(data:image/png;base64,' + sources[i] + ')'
  return <span aria-hidden="true" className="icon symbol" style={{ WebkitMaskImage: url, maskImage: url }} />
}
