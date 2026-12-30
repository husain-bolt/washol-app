(() => {
  const one = selector => document.querySelector(selector)
  const header = one('.site-header')
  const toggle = one('.motion')
  const hero = one('.hero')
  const train = one('.train')
  const lamp = one('.lamp')
  const windows = one('.windows')
  const clock = one('#clock')
  const miniature = one('.time-art')
  const sun = one('.orb')
  const { gsap, ScrollTrigger } = window
  const canAnimate = !!(gsap && ScrollTrigger)
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const wide = matchMedia('(min-width: 961px) and (min-height: 680px)')
  const pointer = matchMedia('(hover: hover) and (pointer: fine)')
  const key = 'washol.urban2d.motion'
  let preference
  try { preference = localStorage.getItem(key) } catch { /* file:// dengan penyimpanan terbatas */ }

  function headerColor() {
    header.classList.toggle('at-top', scrollY < 12)
  }
  headerColor()
  window.addEventListener('scroll', headerColor, { passive: true })

  // Ikuti menit yang ditampilkan demo.js, tanpa menghitung ulang jadwal.
  let lastMinute = -1
  function setSky() {
    const minute = clock.valueAsNumber
    if (minute === lastMinute) return
    lastMinute = minute
    const hour = minute / 60
    const night = hour < 5 || hour >= 19
    const phase = night ? 'malam' : hour < 6.5 || hour >= 17 ? 'senja' :
      hour < 10 ? 'pagi' : hour < 14 ? 'siang' : 'sore'
    miniature.dataset.hour = phase
    const arc = night ? ((hour + 5) % 24) / 10 : (hour - 5) / 14
    sun.style.left = (10 + arc * 69) + '%'
    sun.style.top = (54 - Math.sin(arc * Math.PI) * 45) + '%'
  }
  setSky()
  new MutationObserver(setSky).observe(clock, { attributes: true, attributeFilter: ['aria-valuetext'] })
  for (const control of [lamp, windows]) {
    control.disabled = false
    control.addEventListener('click', () => {
      control.setAttribute('aria-pressed', String(control.getAttribute('aria-pressed') !== 'true'))
    })
  }
  if (!canAnimate) return
  gsap.registerPlugin(ScrollTrigger)
  toggle.hidden = false
  let introPlayed = false
  let context

  function tour(sync) {
    const desktop = wide.matches && one('.hero-intro').scrollHeight <= innerHeight + 1 &&
      one('.hero-product').offsetHeight + header.offsetHeight + 28 < innerHeight
    const room = one('.room')
    if (desktop) {
      document.body.classList.add('touring')
      // Keluarkan tombol dari urutan Tab sebelum bergerak ke luar layar.
      const controls = [[train, 0, .11], [windows, 0, .35], [lamp, .51, 1]]
      function syncFocus() {
        const time = this.time()
        for (const [button, start, end] of controls) {
          const hidden = time < start || time > end
          if (button.inert !== hidden) button.inert = hidden
        }
      }
      lamp.inert = true
      // Kamera menuju jendela tengah. Gerakan hanya mengubah transform dan opasitas.
      const path = gsap.timeline({ defaults: { ease: 'none' }, onUpdate: syncFocus, scrollTrigger: {
        trigger: hero, start: 'top top', end: 'bottom bottom', scrub: .22,
        invalidateOnRefresh: true, onScrubComplete: sync, onUpdate: sync
      }})
      path.addLabel('kota', 0).addLabel('jendela', .28).addLabel('kerja', .5).addLabel('asar', .74)
        .to('.hero-copy', { autoAlpha: 0, y: -65, duration: .15 }, 'kota')
        .to('.noon', { opacity: 1, duration: .24 }, 'kota')
        .to('.solar', { x: () => -innerWidth * .29, y: () => -innerHeight * .21, duration: .32, ease: 'sine.out' }, .08)
        .to('.far', { scale: 1.12, duration: .45 }, 0)
        .to('.district', { scale: 1.45, duration: .42 }, .04)
        .to('.grove', { scale: 1.72, duration: .44 }, .04)
        .to('.canopy', { scale: 2, duration: .32 }, .05)
        .to('.transit', { yPercent: 110, duration: .22 }, .1)
        .to('.facade', { scale: 3.6, y: () => -.25 * innerHeight, duration: .25, ease: 'power2.in' }, .1)
        .to('.facade', { scale: 9, duration: .07 }, .35)
        .fromTo(room, { autoAlpha: 0, scale: .31 }, { autoAlpha: 1, duration: .04 }, .354)
        .to(room, { scale: 1, duration: .15, ease: 'power2.out' }, .373)
        .to('.outdoors', { autoAlpha: 0, duration: .07 }, .405)
        .from('.desk-items', { yPercent: 12, duration: .12 }, .48)
        .from('.product-camera', { scale: .77, yPercent: 6, duration: .22 }, 'kerja')
        .to('.product-signal', { opacity: 1, duration: .07 }, .66)
        .to('.product-signal', { opacity: 0, duration: .08 }, .78)
        .from('.product-panel', { opacity: 0, scale: .72, transformOrigin: '70% 0%', duration: .14, ease: 'power2.out' }, 'asar')
        .to('.desk-items', { yPercent: 5, duration: .12 }, .88)
    } else {
      const short = { trigger: room, start: 'top 97%', end: 'top 20%', scrub: true }
      gsap.timeline({ scrollTrigger: short })
        .from('.product-camera', { scale: .93, duration: .55 })
        .to('.product-signal', { opacity: 1, duration: .18 })
        .from('.product-panel', { y: -14, opacity: .1, duration: .33 })
        .to('.product-signal', { opacity: 0, duration: .18 }, '<')
      gsap.to('.weather', { yPercent: 5, ease: 'none', scrollTrigger: {
        trigger: '.outdoors', start: 'top top', end: 'bottom top', scrub: true
      }})
    }
    gsap.from('.feature-visual', { y: 28, opacity: .78, duration: .65, ease: 'power2.out',
      scrollTrigger: { trigger: '#demo', start: 'top 88%', once: true }, clearProps: 'transform,opacity' })
    gsap.to('.evening i', { y: () => one('.evening').offsetHeight * .6, ease: 'none',
      scrollTrigger: { trigger: '.story', start: 'top bottom', end: 'bottom top', scrub: true, invalidateOnRefresh: true } })
    for (const section of document.querySelectorAll('.story,.downloads,.faq')) {
      gsap.from(section.querySelectorAll('[data-reveal]'), {
        y: desktop ? 28 : 14, opacity: .78, stagger: .09, duration: .6, clearProps: 'transform,opacity',
        scrollTrigger: { trigger: section, start: 'top 88%', once: true }
      })
    }
    gsap.from('.nightscape i', { yPercent: 110, scrollTrigger: {
      trigger: '.nightscape', start: 'top bottom', end: 'bottom 95%', scrub: true
    }})
  }

  function animate() {
    const events = new AbortController()
    const { signal } = events
    const compact = !wide.matches
    const on = (el, type, handler) => el.addEventListener(type, handler, { signal })
    const parts = []
    function decorate(parent, name) {
      const node = document.createElement('div')
      node.className = name
      node.setAttribute('aria-hidden', 'true')
      parent.append(node)
      parts.push(node)
      return node
    }

    const ambient = new Map()
    const visible = new Set()
    const sync = () => {
      for (const [area, tl] of ambient) {
        tl.paused(document.hidden || !visible.has(area) || area.style.visibility === 'hidden')
      }
    }
    tour(sync)
    if (!introPlayed && !location.hash && scrollY < 12) {
      introPlayed = true
      gsap.timeline({ defaults: { ease: 'power3.out', clearProps: 'transform,opacity' } })
        .from('.skyline > svg', { yPercent: 16, duration: .72, stagger: .08 }, .09)
        .from('.solar i', { yPercent: 95, opacity: .25, duration: .82 }, .18)
        .from('.hero h1', { clipPath: 'inset(0 0 98% 0)', y: 15, duration: .8, clearProps: 'clipPath,transform' }, .28)
        .from('.hero-copy p, .hero-copy a', { y: 12, opacity: .25, stagger: .09, duration: .62 }, .56)
    }

    // Satu jadwal per area, berhenti di luar layar atau saat tab disembunyikan.
    const outdoors = one('.outdoors')
    const room = one('.room')
    const observer = new IntersectionObserver(entries => {
      for (const e of entries) {
        if (e.isIntersecting) visible.add(e.target)
        else visible.delete(e.target)
      }
      sync()
    })
    const loop = area => {
      const tl = gsap.timeline({ paused: true })
      ambient.set(area, tl)
      observer.observe(area)
      return tl
    }
    on(document,'visibilitychange',sync)
    const city = loop(outdoors)
    city.to('.clouds', { xPercent: 4, repeat: -1, yoyo: true, duration: 16, ease: 'sine.inOut' }, 0)
      .to('.birds', { xPercent: 85, yPercent: -42, repeat: -1, yoyo: true, duration: 7, ease: 'sine.inOut' }, 0)
    const rail = gsap.timeline({ repeat: -1 })
      .to(train, { x: () => innerWidth * .9, duration: 7, ease: 'power1.in' })
      .set(train, { x: () => -innerWidth * .86 })
      .to(train, { x: 0, duration: 7, ease: 'power1.out' })
      .to({}, { duration: 2 })
    city.add(rail, 0)
    train.disabled = false
    const boost = gsap.to(rail, { paused: true, timeScale: 3, duration: .55, repeat: 1, yoyo: true })
    const depart = gsap.fromTo(rail, { time: 0 }, { time: 2.8, duration: .85, paused: true, immediateRender: false })
    on(train, 'click', event => {
      if (!event.detail && train.matches(':focus-visible')) {
        rail.pause(0)
        depart.restart()
        return
      }
      if (rail.time() >= 7) rail.time(0)
      rail.resume()
      boost.restart()
    })
    on(train, 'focus', () => { if (train.matches(':focus-visible')) rail.pause(0) })
    on(train, 'blur', () => { depart.pause(); rail.resume() })
    on(window,'resize', () => rail.invalidate())
    if (!compact) {
      city.fromTo('.car:not(.cab)', { x: '-38vw' }, { x: '71vw', duration: 12, repeat: -1, ease: 'none' }, -4)
        .fromTo('.cab', { x: '29vw' }, { x: '-79vw', duration: 16, repeat: -1, ease: 'none' }, -4)
        .to('.commuters', { x: '-15vw', duration: 21, repeat: -1, yoyo: true, ease: 'none' }, 0)
        .to('.canopy', { rotation: .45, transformOrigin: '50% 100%', duration: 3, repeat: -1, yoyo: true, ease: 'sine.inOut' }, 0)
      const traffic = one('.traffic')
      city.add(gsap.timeline({ repeat: -1 }).call(() => traffic.classList.add('stop'), [], 6)
        .call(() => traffic.classList.remove('stop'), [], 10), 0)
      loop(room).to('.cup i', { yPercent: -78, opacity: 0, duration: 2, repeat: -1 }, 0)
        .to('.desk-plant', { rotation: 2, duration: 3.4, repeat: -1, yoyo: true }, 0)
    }
    loop(miniature).to('.mini-train', { xPercent: 125, yoyo: true, repeat: -1, duration: 8, ease: 'sine.inOut' })
    loop(one('.nightscape')).to('.nightscape svg', { opacity: .86, duration: 3, repeat: -1, yoyo: true, ease: 'sine.inOut' })

    // Setiap interaksi memakai ulang tween yang sama.
    for (const target of document.querySelectorAll('.button, .platform-option, .footer-top, .lamp')) {
      const child = target.querySelector('.machine div, span, svg, small') || target
      const tween = gsap.to(child, { paused: true, y: target.matches('article') ? -6 : -2, duration: .28, ease: 'back.out(2)' })
      for (const type of ['pointerenter','focusin']) on(target,type,()=>tween.play())
      for (const type of ['pointerleave','focusout']) on(target,type,()=>tween.reverse())
    }
    for (const details of document.querySelectorAll('details')) {
      const reveal = gsap.from(details.querySelector('p'), { paused: true, immediateRender: false,
        opacity: 0, y: -6, duration: .22, clearProps: 'opacity,transform' })
      on(details,'toggle',()=>{ if(details.open) reveal.restart() })
    }
    if (pointer.matches) {
      const follower = decorate(document.body, 'sun-pointer')
      const glint = decorate(one('.nightscape'), 'glint')
      glint.textContent = '✦'
      const halo = decorate(one('.product-screen'), 'halo')
      const follow = (el, duration) => {
        const x = gsap.quickTo(el, 'x', { duration, ease: 'power2.out' })
        const y = gsap.quickTo(el, 'y', { duration, ease: 'power2.out' })
        return (a,b) => { x(a); y(b) }
      }
      const track = follow(follower, .19)
      const grow = gsap.quickTo(follower, 'scale', { duration: .23 })
      const layers = ['.weather','.far','.district','.canopy'].map((name,i) => {
        const move = follow(name, .85 - .11 * i)
        return (x,y) => move(x * (i+1) * 4, y * (i+1) * 2.3)
      })
      const moveLight = follow(halo, .48)
      const moveStar = follow(glint, .45)
      const bend = gsap.quickTo('.desk-plant', 'skewX', { duration: .4 })
      const steam = gsap.quickTo('.cup i', 'x', { duration: .48 })
      let latest, previous
      const flush = () => {
        if (!latest) return
        const {clientX:x, clientY:y, target, timeStamp:t} = latest
        latest = null
        const speed = previous ? Math.min(1, Math.hypot(x-previous.x,y-previous.y)/Math.max(12,t-previous.t)) : 0
        previous = { x,y,t }
        const u = x/innerWidth * 2-1
        const v = y/innerHeight * 2-1
        const action = target.closest('a,button,summary')
        const reading = target.closest('p,h1,h2,h3')
        track(x,y)
        grow(action ? 1.75 : reading ? .25 : .62 + speed * .42)
        follower.classList.toggle('is-near', !!action)
        follower.style.opacity = target.closest('.sim') ? 0 : .85
        if (visible.has(outdoors) && outdoors.style.visibility !== 'hidden') {
          for (const move of layers) move(u,v)
          one('.facade').classList.toggle('near', Math.abs(u)<.19 && v>.25 && v<.69)
        }
        if (visible.has(room) && room.style.visibility !== 'hidden') {
          moveLight(u*innerWidth*.3, v*innerHeight*.3)
          bend(u * (3 + speed*5))
          steam(u*22)
        }
        if (visible.has(one('.nightscape'))) moveStar(u*100,v*30)
      }
      on(document,'pointermove',e=>{
        if (!latest) gsap.ticker.add(flush, true)
        latest = e
      })
      on(document.documentElement,'pointerleave',()=>{
        latest = null
        follower.style.opacity = 0
        for (const move of layers) move(0,0)
      })
      on(toggle,'blur',()=>{ follower.style.opacity = 0 })
      on(document,'keydown',()=>{ follower.style.opacity = 0 })
      signal.addEventListener('abort',()=>gsap.ticker.remove(flush))
    }
    return () => {
      events.abort()
      observer.disconnect()
      train.disabled = true
      for (const button of [train, windows, lamp]) button.inert = false
      one('.traffic').classList.remove('stop')
      one('.facade').classList.remove('near')
      document.body.classList.remove('touring')
      for (const el of parts) el.remove()
    }
  }

  function configure() {
    const active = preference == null ? !reduced.matches : preference === 'on'
    const inTour = document.body.classList.contains('touring')
    const offset = hero.getBoundingClientRect().bottom
    const progress = scrollY / Math.max(1,hero.offsetHeight - innerHeight)
    context?.revert()
    context = active ? gsap.context(animate) : null
    toggle.setAttribute('aria-pressed',String(active))
    toggle.title = active ? 'Matikan animasi' : 'Aktifkan animasi'
    const transitioned = inTour !== document.body.classList.contains('touring')
    if (transitioned && scrollY > 0) {
      const y = offset <= innerHeight ? hero.offsetHeight - offset : progress * (hero.offsetHeight - innerHeight)
      window.scrollTo(0, Math.max(0,y))
    }
    ScrollTrigger.refresh()
  }
  toggle.addEventListener('click', () => {
    preference = context ? 'off' : 'on'
    try { localStorage.setItem(key, preference) } catch { /* Berlaku di halaman ini saja. */ }
    configure()
  })
  reduced.addEventListener('change', () => {
    preference = null
    try { localStorage.removeItem(key) } catch {}
    configure()
  })
  for (const media of [wide,pointer]) media.addEventListener('change', configure)
  configure()
})()
