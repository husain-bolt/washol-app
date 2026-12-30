(() => {
  const header = document.querySelector('.site-header')
  const headerColor = () => header.classList.toggle('at-top', scrollY < 10)
  headerColor()
  window.addEventListener('scroll', headerColor, { passive: true })
  const { gsap, ScrollTrigger } = window
  if (!gsap || !ScrollTrigger) return
  gsap.registerPlugin(ScrollTrigger)
  const toggle = document.querySelector('.motion')
  toggle.hidden = false
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const fine = matchMedia('(hover: hover) and (pointer: fine)')
  const key = 'washol.jeda.motion'
  let preference
  let context
  let introduced = false
  try { preference = localStorage.getItem(key) } catch { /* Halaman lokal bisa menolak penyimpanan. */ }

  function swapLetters(link, on, signal) {
    const label = link.textContent
    const strip = document.createElement('span')
    strip.className = 'swap-label'
    strip.setAttribute('aria-hidden', 'true')
    const letters = Array.from(label, letter => {
      const cell = document.createElement('span')
      cell.className = 'swap-char'
      cell.dataset.letter = cell.textContent = letter
      strip.append(cell)
      return cell
    })
    link.setAttribute('aria-label', label)
    link.replaceChildren(strip)

    // Salinan huruf pada ::after menempati posisi yang sama di akhir gerak.
    const swap = gsap.timeline({ paused: true })
    const play = () => {
      if (swap.isActive()) return
      swap.clear().fromTo(gsap.utils.shuffle(letters), { yPercent: 0 }, {
        yPercent: -100, duration: .6, ease: 'back.out(1.4)', stagger: .025
      }).restart()
    }
    on(link, 'pointerenter', event => { if (event.pointerType !== 'touch') play() })
    on(link, 'focus', () => { if (link.matches(':focus-visible')) play() })
    signal.addEventListener('abort', () => {
      link.textContent = label
      link.removeAttribute('aria-label')
    })
  }

  // Empat tekstur dengan titik tumbuh tetap pada ilustrasi 1536 × 1024.
  // Gambar sekali saat animasi diaktifkan. Hanya opasitas yang berubah per bingkai.
  function paintShrubs() {
    const shrubs = document.querySelector('.shrubs')
    const textures = Array.from({ length: 4 }, () => {
      const canvas = document.createElement('canvas')
      canvas.width = 1152
      canvas.height = 352
      return canvas
    })
    const layers = textures.map(canvas => canvas.getContext('2d'))
    if (layers.some(layer => !layer)) return []

    // Pusat, lebar, tinggi dan panjang sapuan daun pada tiap rumpun.
    const clumps = [
      [471, 877, 110, 40, 11], [570, 863, 78, 28, 12], [645, 885, 96, 29, 11],
      [747, 905, 90, 31, 11], [942, 890, 99, 39, 13], [995, 856, 74, 41, 13],
      [1064, 894, 102, 54, 16], [1057, 833, 82, 36, 14], [1135, 870, 117, 59, 15],
      [1263, 818, 94, 48, 14], [1324, 766, 85, 43, 12], [1392, 757, 68, 34, 13],
      [1432, 797, 139, 48, 23], [1498, 746, 77, 42, 15], [1192, 900, 148, 59, 25],
      [1279, 867, 94, 40, 20], [1320, 941, 174, 80, 28], [1466, 912, 173, 84, 26],
      [1111, 918, 108, 43, 15], [1416, 975, 137, 49, 23], [1496, 862, 104, 56, 20]
    ]
    const leaf = new Path2D('M0 0 Q-5 -7 -16 -3 Q-10 -3 -7 0 Q-4 2 0 0')
    const grass = new Path2D('M0 0 Q-3 -8 -12 -11 Q-6 -7 0 0 M0 0 Q-4 -6 -16 -5 Q-9 -4 0 0')
    let seed = 17
    const random = () => (seed = seed * 16807 % 2147483647) / 2147483647
    clumps.forEach(([x, y, w, h, size], index) => {
      for (let i = 0; i < 80; i++) {
        const u = random() - .5
        const v = random() - .5
        const light = v + u * .42 < .02
        const ctx = layers[(index + (light ? 0 : 2) + i % 2) % layers.length]
        const scale = size / 16 * (.4 + random() * .85)
        ctx.setTransform(scale, 0, 0, scale, x - 384 + u * w, y - 672 + (v + u * u) * h)
        ctx.rotate(u * 1.6 - .42 + random() * .8)
        ctx.globalAlpha = .32 + random() * .54
        ctx.fillStyle = light ? (i % 3 ? '#a6bb61' : '#f3cd61') : (i % 3 ? '#063939' : '#43846a')
        ctx.fill(i % 3 ? leaf : grass)
      }
    })
    shrubs.append(...textures)
    return textures
  }

  function animate() {
    const events = new AbortController()
    const on = (target, name, callback) => target.addEventListener(name, callback, { signal: events.signal })
    const opening = document.querySelector('.opening')
    for (const link of header.querySelectorAll('nav a')) swapLetters(link, on, events.signal)

    if (!introduced && !location.hash && scrollY < 10) {
      gsap.timeline({ defaults: { duration: .85, ease: 'power3.out', clearProps: 'transform,opacity' } })
        .from('.sun i', { yPercent: 30, opacity: .5, duration: 1.3 }, 0)
        .from('.hero h1 > *', { y: 18, opacity: .25, stagger: .075 }, 0)
        .from('.hero-copy p, .hero-copy a', { y: 10, opacity: .4, stagger: .1 }, .2)
    }
    introduced = true

    // Satu gerak dari langit sore ke layar laptop. Guliran halaman tetap native.
    gsap.timeline({
      scrollTrigger: { trigger: opening, start: 'top top', end: 'bottom top', scrub: .55 },
      defaults: { duration: 1, ease: 'sine.inOut' }
    })
      .to('.afternoon', { opacity: 1 }, 0)
      .to('.sun', { yPercent: 75, xPercent: 13 }, 0)
      .to('.mist', { xPercent: 12 }, 0)
      .to('.landscape', { yPercent: 12 }, 0)
      .to('.silk', { scaleY: 2.4 }, 0)
      .to('.hero-copy', { yPercent: -12 }, 0)

    gsap.timeline({
      scrollTrigger: { trigger: '.hero-showcase', start: 'top bottom', end: 'top 26%', scrub: .38 },
      defaults: { ease: 'sine.inOut' }
    })
      .from('.aureole', { yPercent: 15, scale: .62, duration: .85 }, 0)
      .from('.product-camera', { y: 52, scale: .94, duration: .8 }, 0)
      .to('.product-signal', { opacity: 1, duration: .26 }, .26)
      .to('.product-signal', { opacity: 0, duration: .23 }, .74)

    // Selesaikan pembukaan panel meski pengunjung berhenti menggulir.
    gsap.from('.product-panel', {
      y: -12, scale: .92, opacity: 0, transformOrigin: '70% 0', duration: .56, ease: 'power2.out',
      scrollTrigger: { trigger: '.hero-showcase', start: 'top 61%', toggleActions: 'play none none reverse' }
    })
    for (const section of document.querySelectorAll('#demo, .story, .downloads, .faq')) {
      gsap.from(section.querySelectorAll('[data-reveal], .feature-copy, .feature-visual'), {
        y: 20, opacity: .78, duration: .65, stagger: .09, ease: 'power2.out', clearProps: 'transform,opacity',
        scrollTrigger: { trigger: section, start: 'top 88%', once: true }
      })
    }
    for (const details of document.querySelectorAll('details')) {
      const show = gsap.from(details.querySelector('p'), { y: -5, opacity: 0, paused: true,
        duration: .24, immediateRender: false, clearProps: 'transform,opacity' })
      on(details, 'toggle', () => {
        if (details.open) show.restart()
        ScrollTrigger.refresh()
      })
    }

    // Kedua ujung lintasan berada di luar bingkai agar putaran tidak terlihat.
    const glide = gsap.fromTo('.flight', { x: 0, xPercent: -100 }, {
      paused: true, xPercent: 250, duration: 17, ease: 'none', repeat: -1, repeatDelay: .65
    }).progress(.38)
    const breeze = gsap.timeline({ paused: true, defaults: {
      ease: 'sine.inOut', repeat: -1, yoyo: true
    } })
      .to('.bough', { rotation: -2.2, transformOrigin: '100% 50%', duration: 3.7 }, 0)
      .to('.twig', { rotation: 3.8, transformOrigin: '100% 50%', duration: 2.2, stagger: .34 }, .28)
    const textures = paintShrubs()
    textures.forEach((layer, index) => {
      // Selisih seperempat siklus menjaga dua tekstur selalu saling membaur.
      const phase = index / textures.length
      breeze.fromTo(layer, { opacity: 0 }, {
        opacity: .85, duration: 2.7, yoyo: false,
        ease: t => .5 - .5 * Math.cos(2 * Math.PI * (t + phase))
      }, 0)
    })
    let visible = false
    const sync = () => {
      const paused = !visible || document.hidden
      glide.paused(paused)
      breeze.paused(paused)
    }
    const observer = new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting
      sync()
    })
    observer.observe(opening)
    on(document, 'visibilitychange', sync)

    let speck
    if (fine.matches) {
      speck = document.createElement('i')
      speck.className = 'speck'
      speck.setAttribute('aria-hidden', 'true')
      document.body.append(speck)
      const follow = (target, duration) => {
        const x = gsap.quickTo(target, 'x', { duration, ease: 'power2.out' })
        const y = gsap.quickTo(target, 'y', { duration, ease: 'power2.out' })
        return (a, b) => { x(a); y(b) }
      }
      const move = follow(speck, .21)
      const scaleX = gsap.quickTo(speck, 'scaleX', { duration: .26 })
      const scaleY = gsap.quickTo(speck, 'scaleY', { duration: .26 })
      const sun = follow('.sun', .9)
      const mist = follow('.mist', .82)
      const lift = gsap.quickTo('.flight', 'y', { duration: .64, ease: 'power2.out' })
      let frame = 0
      let latest
      const draw = () => {
        frame = 0
        const { clientX: x, clientY: y, target } = latest
        const action = !!target.closest('a,button,summary')
        move(x, y)
        const size = action ? 1.9 : target.closest('p,h1,h2,h3') ? .32 : .76
        scaleX(size)
        scaleY(size)
        speck.classList.toggle('over', action)
        speck.style.opacity = target.closest('.sim') ? 0 : .82
        if (!visible) return
        const u = 2 * x / innerWidth - 1
        const v = 2 * y / innerHeight - 1
        sun(u * 10, v * 7)
        mist(-u * 16, -v * 5)
        lift(v * 12)
      }
      const hide = () => {
        cancelAnimationFrame(frame)
        frame = 0
        speck.style.opacity = 0
      }
      on(document, 'pointermove', event => {
        if (event.pointerType === 'touch') return
        latest = event
        if (!frame) frame = requestAnimationFrame(draw)
      })
      on(document.documentElement, 'pointerleave', hide)
      on(document, 'keydown', hide)
      events.signal.addEventListener('abort', hide)
    }
    return () => {
      events.abort()
      observer.disconnect()
      for (const texture of textures) texture.remove()
      speck?.remove()
    }
  }

  function configure() {
    const active = preference == null ? !reduced.matches : preference === 'on'
    document.documentElement.classList.remove('jeda-motion')
    context?.revert()
    context = active ? gsap.context(animate) : null
    document.documentElement.classList.toggle('jeda-motion', active)
    toggle.setAttribute('aria-pressed', String(active))
    toggle.title = active ? 'Matikan animasi' : 'Aktifkan animasi'
  }
  toggle.addEventListener('click', () => {
    preference = context ? 'off' : 'on'
    try { localStorage.setItem(key, preference) } catch { /* Berlaku untuk sesi ini. */ }
    configure()
  })
  reduced.addEventListener('change', () => {
    preference = null
    try { localStorage.removeItem(key) } catch {}
    configure()
  })
  fine.addEventListener('change', configure)
  configure()
})()
