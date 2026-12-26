// Contoh hasil Place::day di Washol, termasuk Subuh hari berikutnya.
const examples = {
  Jakarta: ['19 Februari 2026', 'WIB', '04:42','12:09','15:20','18:18','19:28','04:42'],
  Makassar: ['21 Desember 2026', 'WITA', '04:25','12:03','15:30','18:16','19:31','04:26'],
  Jayapura: ['21 Desember 2026', 'WIT', '04:05','11:37','15:04','17:46','19:01','04:06']
}
const names = ['Subuh','Zuhur','Asar','Magrib','Isya','Subuh besok']
const byId = id => document.getElementById(id)
const city = byId('city')
const clock = byId('clock')
const markers = byId('markers')
const announce = byId('announce')
const secondsInDay = 86400
const format = totalSeconds => {
  const total = Math.max(0, Math.floor(totalSeconds))
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor(total % 3600 / 60)
  const seconds = total % 60
  return [hours,minutes,seconds].map(value => String(value).padStart(2,'0')).join(':')
}
const spoken = totalSeconds => {
  const total = Math.max(0, Math.round(totalSeconds))
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor(total % 3600 / 60)
  return [hours && hours + ' jam',minutes && minutes + ' menit'].filter(Boolean).join(' ') || 'kurang dari satu menit'
}
let current = clock.valueAsNumber * 60
let updatedAt = Date.now()
let shownSecond = Math.floor(current)
let sceneKey = ''

function render() {
  const [date, zone, ...times] = examples[city.value]
  const prayers = times.map((time, index) => {
    const [h,m] = time.split(':').map(Number)
    return (h * 60 + m) * 60 + (index === 5 ? secondsInDay : 0)
  })
  const next = prayers.findIndex(at => at > current)
  const shown = Math.floor(current)
  const minuteValue = Math.floor(shown / 60)
  byId('hour').textContent = format(shown)
  clock.value = String(minuteValue)
  clock.style.setProperty('--progress', minuteValue / 1439 * 100 + '%')
  city.title = city.options[city.selectedIndex].textContent
  const aria = format(shown).slice(0,5) + ' ' + zone
  if (clock.getAttribute('aria-valuetext') !== aria) clock.setAttribute('aria-valuetext', aria)
  byId('time').textContent = format(Math.ceil(prayers[next] - current))
  const key = city.value + ':' + next
  if (key === sceneKey) return
  sceneKey = key
  byId('date').textContent = date + ' · ' + zone
  byId('next').textContent = names[next] + ' pukul ' + times[next]
  markers.replaceChildren(...prayers.slice(0,5).map(at => {
    const dot = document.createElement('span')
    dot.style.left = at / secondsInDay * 100 + '%'
    return dot
  }))
  byId('prayers').replaceChildren(...times.slice(0,5).map((time, i) => {
    const item = document.createElement('li')
    item.className = i === next ? 'row selected' : 'row'
    const value = document.createElement('b')
    value.textContent = time
    item.append(names[i] + (i === next ? ' · Berikutnya' : ''), value)
    return item
  }))
  announce.textContent = names[next] + ' pukul ' + times[next] + ', ' + spoken(prayers[next] - current) + ' lagi.'
}

function sync() {
  const now = Date.now()
  current = (current + (now - updatedAt) / 1000) % secondsInDay
  updatedAt = now
  const second = Math.floor(current)
  if (second === shownSecond) return
  shownSecond = second
  render()
}

clock.addEventListener('input', () => {
  current = clock.valueAsNumber * 60
  updatedAt = Date.now()
  shownSecond = Math.floor(current)
  render()
})
city.addEventListener('change', render)
render()
byId('scrubber-hint').hidden = false
byId('demo-fallback').hidden = true
city.disabled = false
clock.disabled = false
setInterval(sync, 250)
