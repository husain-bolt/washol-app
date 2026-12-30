(() => {
  const header = document.querySelector('.site-header')
  const hero = document.querySelector('.hero')
  const city = hero.querySelector('.hero-landscape')
  const desk = hero.querySelector('.hero-dusk')
  function updateHeader() {
    header.classList.toggle('over-city', scrollY < 12)
  }
  updateHeader()
  window.addEventListener('scroll', updateHeader, { passive: true })

  const { gsap, ScrollTrigger } = window
  if (!gsap || !ScrollTrigger) return
  gsap.registerPlugin(ScrollTrigger)

  const media = gsap.matchMedia()
  let opened = false
  media.add({
    motion: '(prefers-reduced-motion: no-preference)',
    wide: '(min-width: 961px) and (min-height: 671px)',
    pointer: '(hover: hover) and (pointer: fine)'
  }, ({ conditions: { motion, wide, pointer } }) => {
    if (!motion) return
    const listeners = new AbortController()
    const { signal } = listeners
    if (!opened && scrollY < 12 && !location.hash) {
      opened = true
      gsap.timeline({ defaults: { ease: 'power3.out' } })
        .from('.hero h1 > *', {
          clipPath: 'inset(0 0 100% 0)', y: 18, stagger: .095, duration: .76,
          clearProps: 'clipPath,transform'
        })
        .from('.hero-copy p, .hero-copy .button', {
          y: 12, opacity: .2, stagger: .09, duration: .5, clearProps: 'transform,opacity'
        }, .36)
    }

    // Kedalaman, cahaya sore, lalu fokus ke indikator. Gulir tetap mengikuti browser.
    const light = document.createElement('div')
    light.className = 'window-light'
    city.append(light)
    const scene = gsap.timeline({
      defaults: { ease: 'none' },
      scrollTrigger: {
        trigger: hero, start: 'top top', end: 'bottom bottom',
        scrub: wide ? .24 : true, invalidateOnRefresh: true
      }
    })
    scene.to(city, { scale: wide ? 1.12 : 1.035, yPercent: -1, duration: 1 }, 0)
      .to(light, { xPercent: 7, yPercent: 15, opacity: .4, duration: 1 }, 0)
      .to(desk, { scale: wide ? 1.075 : 1.025, transformOrigin: 'center bottom', duration: 1 }, 0)
      .from('.product-camera', { scale: wide ? .79 : .94, duration: .83, ease: 'sine.inOut' }, 0)
      .to('.product-signal', { opacity: 1, duration: .18 }, .27)
      .to('.product-signal', { opacity: 0, duration: .16 }, .64)
      .from('.product-panel', {
        scale: wide ? .72 : .97, y: -14, opacity: 0, duration: .29, ease: 'power2.out'
      }, wide ? .52 : .32)
    if (wide) {
      scene.to('.hero-copy', { y: -44, duration: .69 }, 0)
      // Gunakan lapisan buram tetap agar hanya opasitas yang berubah.
      const soft = document.createElement('div')
      soft.className = 'city-focus'
      city.append(soft)
      scene.from(soft, { opacity: 0, duration: .55 }, .28)
    }
    if (wide && pointer) {
      const moveCity = gsap.quickTo(city, 'x', { duration: .8, ease: 'power2.out' })
      const moveDesk = gsap.quickTo(desk, 'x', { duration: .65, ease: 'power2.out' })
      const move = ratio => {
        moveCity(-8 * ratio)
        moveDesk(12 * ratio)
      }
      hero.addEventListener('pointermove', event => move(2 * event.clientX / innerWidth - 1), { signal })
      hero.addEventListener('pointerleave', () => move(0), { signal })
      gsap.fromTo(light, { scale: .88 }, {
        scale: 1.14, duration: 4.5, ease: 'sine.inOut',
        scrollTrigger: { trigger: hero, start: 'top top', end: 'bottom top', toggleActions: 'play pause resume pause' }
      })
    }

    gsap.from('.feature-copy, .feature-visual', {
      y: wide ? 28 : 12, opacity: .78, stagger: .1, duration: .6, ease: 'power2.out',
      clearProps: 'transform,opacity', scrollTrigger: { trigger: '#demo', start: 'top 90%', once: true }
    })
    gsap.fromTo('.story-image', { yPercent: -5 }, {
      yPercent: 5, ease: 'none',
      scrollTrigger: { trigger: '.story', start: 'top bottom', end: 'bottom top', scrub: true }
    })
    for (const section of document.querySelectorAll('.story, .downloads, .faq')) {
      gsap.from(section.querySelectorAll('[data-reveal]'), {
        y: wide ? 24 : 12, opacity: .8, stagger: .1, duration: .55, ease: 'power2.out',
        clearProps: 'transform,opacity', scrollTrigger: { trigger: section, start: 'top 87%', once: true }
      })
    }
    for (const arrow of document.querySelectorAll('.button span, .footer-top span')) {
      const button = arrow.parentElement
      const hover = gsap.to(arrow, {
        paused: true, duration: .2, ease: 'power2.out',
        x: button.classList.contains('button-outline') ? 3 : 0,
        y: arrow.classList.contains('button-arrow') ? 3 : -3
      })
      for (const type of ['pointerenter', 'focus']) button.addEventListener(type, () => hover.play(), { signal })
      for (const type of ['pointerleave', 'blur']) button.addEventListener(type, () => hover.reverse(), { signal })
    }
    for (const details of document.querySelectorAll('details')) {
      const answer = details.querySelector('p')
      const show = gsap.from(answer, {
        paused: true, immediateRender: false, y: -6, opacity: 0,
        duration: .22, ease: 'power2.out', clearProps: 'transform,opacity'
      })
      details.addEventListener('toggle', () => {
        if (details.open) show.restart()
      }, { signal })
    }
    return () => {
      listeners.abort()
      light.remove()
      city.querySelector('.city-focus')?.remove()
    }
  })
})()
