const { gsap, ScrollTrigger } = window
const scene = document.querySelector('[data-scene]')

if (gsap && ScrollTrigger && scene) {
  gsap.registerPlugin(ScrollTrigger)

  const header = document.querySelector('.site-header')
  const target = gsap.utils.selector(scene)
  const media = gsap.matchMedia()
  let playedIntro = false

  media.add({
    motion: '(prefers-reduced-motion: no-preference)',
    wide: '(min-width: 960px) and (min-height: 660px)'
  }, ({ conditions }) => {
    if (!conditions.motion) return
    const { wide } = conditions
    scene.classList.add('has-scroll-motion')

    if (!playedIntro) {
      playedIntro = true
      const headingLines = target('.hero-copy h1 > *')
      const intro = gsap.timeline({ defaults: { ease: 'power3.out', clearProps: 'transform,opacity' } })

      intro.from(headingLines, {
        yPercent: 24, opacity: 0, duration: 0.62, stagger: 0.1
      }).from(target('.hero-copy p'), {
        y: 16, opacity: 0, duration: 0.48
      }, 0.28).from(target('.hero-copy .button'), {
        y: 12, opacity: 0.55, duration: 0.42
      }, 0.43)
    }

    const day = gsap.timeline({
      defaults: { ease: 'none' },
      scrollTrigger: {
        id: 'washol-hero',
        trigger: scene,
        start: () => getComputedStyle(header).position === 'sticky' ? `top top+=${header.offsetHeight}` : 'top top',
        end: 'bottom 58%',
        scrub: wide ? 0.36 : true,
        invalidateOnRefresh: true
      }
    })

    day.addLabel('fajar', 0)
      .addLabel('aplikasi', 0.16)
      .addLabel('asar', 0.52)
      .addLabel('senja', 0.71)
      .to(target('.hero-dusk'), { opacity: 0.15, duration: 0.41 }, 'fajar')
      .to(target('.hero-dusk'), { opacity: 0.92, duration: 0.59 }, 0.41)
      .to(target('.hero-scroll span'), { scaleY: 1, duration: 0.38 }, 'fajar')
      .fromTo(target('.hero-product'), {
        y: wide ? 76 : 26, opacity: 0
      }, {
        y: 0, opacity: 1, duration: 0.31, ease: 'power2.out'
      }, 'aplikasi')
      .fromTo(target('.product-panel'), {
        y: wide ? 30 : 14
      }, {
        y: wide ? -13 : -6, duration: 0.38, ease: 'sine.out'
      }, 0.24)
      .to(target('.product-panel'), { y: 0, duration: 0.29, ease: 'sine.inOut' }, 'senja')
      .to(target('.product-signal'), { opacity: 1, duration: 0.12 }, 'asar')
      .to(target('.product-signal'), { opacity: 0, duration: 0.22 }, 'senja')

    if (wide) {
      day.to(target('.hero-copy'), { y: -38, duration: 0.43 }, 'fajar')
        .fromTo(target('.product-camera'), {
          transformPerspective: 980, rotationX: 8, rotationY: -6, scale: 0.965
        }, {
          rotationX: 0, rotationY: 0, scale: 1, duration: 0.48, ease: 'power2.out'
        }, 'aplikasi')
    }

    const demo = document.querySelector('#demo')
    const handoff = gsap.timeline({
      defaults: { ease: 'sine.inOut' },
      scrollTrigger: {
        id: 'washol-demo-handoff',
        trigger: demo,
        start: 'top bottom',
        end: 'top 53%',
        scrub: wide ? 0.28 : true
      }
    })

    handoff.to(target('.hero-showcase'), {
      y: wide ? -34 : -14, opacity: wide ? 0.36 : 0.55, duration: 0.88
    }, 0.12).fromTo(demo.querySelector('.feature-visual'), {
      y: wide ? 32 : 14, opacity: 0.76
    }, {
      y: 0, opacity: 1, duration: 0.86
    }, 0.14).fromTo(demo.querySelector('.feature-copy'), {
      y: wide ? 20 : 10, opacity: 0.86
    }, {
      y: 0, opacity: 1, duration: 0.68
    }, 0.32)

    gsap.fromTo('.story-image', { yPercent: -8 }, {
      yPercent: 8,
      ease: 'none',
      scrollTrigger: { trigger: '.story', start: 'top bottom', end: 'bottom top', scrub: true }
    })

    gsap.utils.toArray('main section:not([data-scene], #demo)').forEach(section => {
      const elements = gsap.utils.toArray('[data-reveal]', section)
      if (!elements.length) return

      gsap.from(elements, {
        y: wide ? 32 : 14,
        opacity: 0.72,
        duration: 0.58,
        stagger: 0.09,
        ease: 'power2.out',
        clearProps: 'transform,opacity',
        scrollTrigger: { trigger: section, start: 'top 82%', once: true }
      })
    })

    return () => scene.classList.remove('has-scroll-motion')
  })
}
