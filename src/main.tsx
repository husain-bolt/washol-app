import { useCallback, useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { listen } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'
import { Icon, Symbols } from './icons'
import './tokens.css'
import './style.css'

type Prayer = { name: string; time: string; at: number; official: boolean }
type Snapshot = {
  city: string; zone: string; automatic: boolean; mac: boolean; windows: boolean; alerts: boolean
  cities: string[]; now: number; today: Prayer[]; next: Prayer | null; warning?: string
  locationError?: string; fallback: boolean; stale: boolean
}
type Action = 'city' | 'locate' | 'alerts'
const hide = () => invoke('hide')

function Schedule({ data }: { data: Snapshot }) {
  const { today, next, now, zone } = data
  const date = new Date(today[0].at * 1000).toLocaleDateString('id-ID', {
    timeZone: zone, weekday: 'long', day: 'numeric', month: 'short'
  })
  const tomorrow = next && next.at > today[4].at
  const source = 'Kementerian Agama Republik Indonesia'
  const showDaySource = !next || next.official !== today[0].official
  const remaining = Math.max(0, (next?.at ?? now) - now)
  const [h, m, s] = [Math.floor(remaining / 3600), Math.floor(remaining / 60) % 60, remaining % 60]
  const label = next ? next.name + (tomorrow ? ' besok' : '') + ' pukul ' + next.time : 'Memperbarui jadwal…'
  return <>
    <section className="hero" aria-label="Salat berikutnya">
      <strong aria-live="polite" aria-atomic="true">{label}</strong>
      {next && <>
        <div className="timer" role="timer" aria-live="off"
          aria-label={h+' jam '+m+' menit '+s+' detik menuju '+next.name}>
          {[h,m,s].map(part => String(part).padStart(2, '0')).join(':')}
        </div>
        <span>{next.official ? source : 'Perkiraan · cek jadwal setempat'}</span>
      </>}
    </section>
    <div className="heading"><h2>Jadwal salat</h2><span>{date}</span></div>
    {showDaySource && <small className="day-source">{today[0].official ? source : 'Perkiraan lokal'}</small>}
    <ol aria-label="Jadwal salat" role="list">
      {today.map((prayer, i) => {
        const active = prayer.at === next?.at
        const past = prayer.at <= now
        return <li key={prayer.name} className={active ? 'active' : past ? 'past' : ''}>
          <Icon name={i} /><span>{prayer.name}</span>
          <span className="status" title={past ? 'Waktu sudah lewat' : undefined}>
            {active && 'Berikutnya'}
            {past && <><Icon name="check" /><span className="sr">Waktu sudah lewat</span></>}
            {!active && !past && <span className="sr">Akan datang</span>}
          </span>
          <time>{prayer.time}</time>
        </li>
      })}
    </ol>
  </>
}

type LoginStatus = 'enabled' | 'notRegistered' | 'requiresApproval' | 'unavailable'

function Preferences() {
  const dialog = useRef<HTMLDialogElement>(null)
  const [login, setLogin] = useState<LoginStatus>()
  const [pending, setPending] = useState(false)
  const check = useCallback(async (enabled?: boolean) => {
    setPending(true)
    try {
      setLogin(await invoke<LoginStatus>('login', { enabled: enabled ?? null }))
    } catch {
      setLogin('unavailable')
    } finally {
      setPending(false)
    }
  }, [])
  useEffect(() => {
    const focus = () => { if (dialog.current?.open) void check() }
    window.addEventListener('focus', focus)
    return () => window.removeEventListener('focus', focus)
  }, [check])
  const enabled = login === 'enabled'
  return <>
    <button className="icon-only" aria-haspopup="dialog" aria-label="Pengaturan" title="Pengaturan"
      onClick={() => { dialog.current?.showModal(); void check() }}><Icon name="settings" /></button>
    <dialog ref={dialog} aria-labelledby="preferences-title">
      <div className="heading">
        <h2 id="preferences-title">Pengaturan</h2>
        <button className="icon-only" aria-label="Tutup pengaturan" onClick={() => dialog.current?.close()}><Icon name="close" /></button>
      </div>
      <label className="login">
        <input type="checkbox" role="switch" checked={enabled} disabled={pending || !login || login === 'unavailable' || login === 'requiresApproval'}
          onChange={event => void check(event.currentTarget.checked)} />
        Buka saat masuk ke Mac
      </label>
      {(login === 'requiresApproval' || login === 'unavailable') && <>
        <p role="status">{login === 'requiresApproval' ? 'Izinkan Washol di Item Masuk.' : 'Status masuk otomatis belum tersedia.'}</p>
        <button className="primary" onClick={() => invoke('login_settings')}>Buka Item Masuk</button>
      </>}
    </dialog>
  </>
}

function App() {
  const [data, setData] = useState<Snapshot>()
  const [symbols, setSymbols] = useState<string[]>([])
  const [busy, setBusy] = useState<Action>()
  const [error, setError] = useState<{source: 'location' | 'other'; message: string}>()
  const [query, setQuery] = useState('')
  const [blocked, setBlocked] = useState<boolean>()
  const [choosing, setChoosing] = useState(false)
  const [readFailed, setReadFailed] = useState(false)
  const dialog = useRef<HTMLDialogElement>(null)
  const opener = useRef<HTMLButtonElement>(null)
  const search = useRef<HTMLInputElement>(null)
  const seq = useRef(0)
  const refresh = useCallback(async () => {
    const id = ++seq.current
    try {
      const result = await invoke<Snapshot>('snapshot')
      if (id === seq.current) { setData(result); setReadFailed(false) }
    } catch {
      if (id === seq.current) setReadFailed(true)
    }
  }, [])
  const checkPermission = useCallback(async () => {
    const status = await invoke<boolean | null>('alerts_denied').catch(() => null)
    // If macOS times out, keep a known denial or use the scheduler's warning.
    setBlocked(previous => status ?? (previous ? true : undefined))
  }, [])

  useEffect(() => {
    // Rust keeps time for both surfaces. Hidden windows receive no ticks.
    const ticks = listen('washol-tick', refresh)
    const focus = () => { void refresh(); void checkPermission() }
    const keys = (event: KeyboardEvent) => {
      const modifier = event.metaKey || event.ctrlKey
      if ((event.key === 'Escape' && !document.querySelector('dialog[open]')) ||
          (event.metaKey && event.key.toLowerCase() === 'm')) {
        event.preventDefault()
        void hide()
      } else if (modifier && ['+', '=', '-', '0'].includes(event.key)) {
        event.preventDefault()
        const root = document.documentElement
        const current = Number(root.dataset.scale || 100)
        const scale = event.key === '0' ? 100 : Math.max(100, Math.min(200, current + (event.key === '-' ? -25 : 25)))
        root.dataset.scale = String(scale)
        root.style.fontSize = scale + '%'
        if (document.activeElement !== document.body) document.activeElement?.scrollIntoView({ block: 'nearest' })
      }
    }
    window.addEventListener('focus', focus)
    window.addEventListener('keydown', keys)
    void Promise.all([refresh(), invoke<string[]>('symbols').then(setSymbols).catch(() => {})])
      .then(() => invoke('ready')).then(focus)
    return () => {
      void ticks.then(unlisten => unlisten())
      window.removeEventListener('focus', focus)
      window.removeEventListener('keydown', keys)
    }
  }, [refresh, checkPermission])

  async function change(action: Action, index?: number) {
    if (busy) return
    setError(undefined)
    setBusy(action)
    try {
      await invoke('change', { action, index })
      await refresh()
      if (action === 'alerts') await checkPermission()
      dialog.current?.close()
    } catch (e) {
      const failed = String(e)
      if (failed === 'save-failed') {
        await refresh()
        dialog.current?.close()
        setError({ source: 'other', message: 'Pilihan hanya berlaku sementara. Pengaturan gagal disimpan.' })
      } else {
        setError({ source: action === 'alerts' ? 'other' : 'location', message: failed })
      }
    } finally {
      setBusy(undefined)
    }
  }

  function choose() {
    setQuery('')
    setChoosing(true)
    dialog.current?.showModal()
    search.current?.focus()
  }
  async function settings(location: boolean) {
    const ok = await invoke<boolean>('open_settings', { location }).catch(() => false)
    if (!ok) setError({source: 'other', message: data?.windows
      ? 'Buka Pengaturan Windows → Privasi & keamanan → Lokasi.'
      : 'Buka Pengaturan Sistem lalu periksa izin Washol.'})
  }
  if (!data) return <main role="status">{readFailed ? 'Jadwal belum tersedia.' : 'Menyiapkan Washol…'}
    {readFailed && <button onClick={refresh}>Coba lagi</button>}</main>

  const deniedAlerts = blocked ?? (data.warning === 'alerts-denied')
  const enabled = data.alerts && !deniedAlerts
  const alertText = deniedAlerts ? 'Buka pengaturan notifikasi' : enabled ? 'Matikan notifikasi' : 'Aktifkan notifikasi'
  const cities = data.cities.map((name, index) => ({name, index}))
    .filter(({name}) => name.toLowerCase().includes(query.trim().toLowerCase()))
    .sort((a,b) => a.name.localeCompare(b.name, 'id'))
  const locationError = error ? (error.source === 'location' ? error.message : undefined) : data.locationError
  const denied = locationError === 'location-denied'
  const locationFailed = !!locationError
  const last = data.automatic && locationFailed
  const notice = denied ? 'Lokasi nonaktif. Izinkan akses lokasi atau pilih kota.' :
    error?.message || locationError
  const alertWarning = deniedAlerts ? 'Notifikasi dinonaktifkan di pengaturan sistem.' :
    data.warning === 'alerts-denied' ? '' : data.warning
  const recovery = notice && <div className="note error" role="alert">
    <p>{notice}{last && ' Jadwal memakai lokasi terakhir.'}</p>
    {(denied || (data.windows && locationFailed)) && <button onClick={() => settings(true)}>Buka pengaturan lokasi</button>}
    {locationFailed && !choosing && <button onClick={choose}>Perbarui lokasi</button>}
    {error?.source === 'other' && <button onClick={() => setError(undefined)}>Tutup pesan</button>}
  </div>

  return <Symbols.Provider value={symbols}><main>
    <header>
      <h1>
        <picture>
          <source media="(prefers-color-scheme: dark)" srcSet="/washol-white.svg" />
          <img src="/washol.svg" width="120" height="30" alt="Washol" />
        </picture>
      </h1>
      {data.mac && <Preferences />}
      <button className="icon-only" aria-label="Sembunyikan panel" title="Sembunyikan panel (Esc)" onClick={hide}><Icon name="minus" /></button>
    </header>
    {!choosing && recovery}
    {alertWarning && <div className="note" role="status"><p>{alertWarning}</p>
      {deniedAlerts && <button onClick={() => settings(false)}>Buka pengaturan notifikasi</button>}
    </div>}
    {readFailed || data.stale ? <div className="note error" role="alert">
      <p>Jadwal belum diperbarui. Hitung mundur dijeda.</p>
      <button onClick={refresh}>Coba lagi</button>
    </div> : data.fallback ? <div className="note" role="alert">
      <p>Pengaturan tidak terbaca. {data.city} dipilih sementara. Konfirmasi lokasi untuk melihat jadwal.</p>
      <button onClick={choose}>Pilih lokasi</button>
    </div> : <Schedule data={data} />}
    <footer>
      <button ref={opener} className="location" title={'Perbarui lokasi · '+data.city+' · '+data.zone}
        aria-label={'Perbarui lokasi, '+data.city+(last ? ', lokasi terakhir' : data.automatic ? ', lokasi otomatis' : ', pilihan manual')}
        aria-haspopup="dialog" onClick={choose}>
        <Icon name="location" />
        <span>{data.city}{last ? ' (terakhir)' : ''}
          <small>{data.automatic ? (data.windows ? 'Otomatis · ' + data.zone : 'Lokasi otomatis') : 'Pilihan manual'}</small>
        </span>
        <Icon name="expand" />
      </button>
      {data.mac && !data.fallback && <button className="icon-only" disabled={!!busy} title={alertText}
        role={deniedAlerts ? 'button' : 'switch'} aria-checked={deniedAlerts ? undefined : enabled}
        aria-label={deniedAlerts ? alertText : 'Notifikasi salat'} aria-description={alertText}
        onClick={() => deniedAlerts ? settings(false) : change('alerts')}>
        <Icon name={enabled ? 'bell' : 'muted'} />
      </button>}
      <button onClick={() => invoke('quit')}>Keluar</button>
    </footer>
    {data.mac && <span className="sr" role="status">{busy === 'alerts' ? 'Memperbarui pengingat…' : enabled ? 'Notifikasi aktif' : 'Notifikasi nonaktif'}</span>}
    {busy === 'alerts' && <p>Memperbarui pengingat…</p>}
    <dialog ref={dialog} aria-labelledby="location-title" onClose={() => {setChoosing(false); opener.current?.focus()}}>
      <div className="heading">
        <h2 id="location-title">Lokasi jadwal</h2>
        <button className="icon-only" aria-label="Tutup pilihan lokasi" onClick={() => dialog.current?.close()}><Icon name="close" /></button>
      </div>
      {(data.mac || data.windows) && <>
        <button className="primary" disabled={!!busy} onClick={() => change('locate')}>
          <Icon name="locate" />{busy === 'locate' ? 'Mencari lokasi…' : data.windows ? 'Gunakan lokasi laptop' : 'Gunakan lokasi Mac'}
        </button>
        {data.windows
          ? <p>Washol memakai zona waktu Windows dan menyimpan koordinat terakhir di laptop. Lokasi diperbarui saat dibuka, setiap 30 menit, dan saat laptop bangun. Pilih kota untuk menghentikannya.</p>
          : <p>Washol memperbarui lokasi saat dibuka, setiap 30 menit, dan saat Mac bangun. Koordinat terakhir disimpan di Mac. Pilih kota untuk menghentikan pembaruan otomatis.</p>}
      </>}
      <p>Washol memakai jadwal SIHAT Kementerian Agama Republik Indonesia bila tersedia untuk wilayah dan tanggal ini. Label “Perkiraan” menandai hitungan lokal yang bisa berbeda dari masjid setempat.</p>
      <label className="search"><Icon name="search" /><input ref={search} type="search" aria-label="Cari kota"
        placeholder="Cari kota" value={query} onChange={e => setQuery(e.target.value)} /></label>
      {choosing && recovery}
      <span className="sr" role="status">{busy === 'locate' ? 'Mencari lokasi…' : busy === 'city' ? 'Memperbarui jadwal…' : ''}</span>
      <div className="cities">
        {cities.map(({name, index}) => <button key={name} disabled={!!busy} onClick={() => change('city',index)}
          aria-pressed={!data.automatic && data.city === name}>{name}
          {!data.automatic && data.city === name && <Icon name="check" />}
        </button>)}
        {!cities.length && <p>Kota belum tersedia. Coba kota lain.</p>}
      </div>
    </dialog>
  </main></Symbols.Provider>
}
createRoot(document.getElementById('root')!).render(<App />)
