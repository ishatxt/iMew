/* ============================================================================
   iMew Showcase — Lenis Smooth Scroll + GSAP 3 / ScrollTrigger Animations
   GPU-composited transforms & opacity only, with full reduced-motion bypass.
   ============================================================================ */

(function () {
  "use strict";

  document.addEventListener("DOMContentLoaded", () => {
    const prefersReducedMotion =
      window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

    const hasGSAP = typeof window.gsap !== "undefined";
    const hasScrollTrigger = typeof window.ScrollTrigger !== "undefined";
    const hasLenis = typeof window.Lenis !== "undefined";

    // Helper: set benchmark bars & numbers immediately if motion is reduced / CDN blocked
    function snapBenchmarks() {
      document.querySelectorAll("[data-bar-width]").forEach((bar) => {
        bar.style.width = bar.dataset.barWidth + "%";
      });
    }

    if (prefersReducedMotion || !hasGSAP || !hasScrollTrigger) {
      snapBenchmarks();
      return;
    }

    const gsap = window.gsap;
    const ScrollTrigger = window.ScrollTrigger;
    gsap.registerPlugin(ScrollTrigger);

    // ------------------------------------------------------------------------
    // 1. Lenis Smooth Scroll synced with GSAP ticker + ScrollTrigger
    // ------------------------------------------------------------------------
    let lenis = null;
    if (hasLenis) {
      lenis = new window.Lenis({
        duration: 1.05,
        easing: (t) => Math.min(1, 1.001 - Math.pow(2, -10 * t)),
        smoothWheel: true,
        touchMultiplier: 1.5,
      });

      lenis.on("scroll", ScrollTrigger.update);

      gsap.ticker.add((time) => {
        lenis.raf(time * 1000);
      });
      gsap.ticker.lagSmoothing(0);

      // Smooth anchor scrolling via Lenis
      document.querySelectorAll('a[href^="#"]').forEach((anchor) => {
        anchor.addEventListener("click", (e) => {
          const href = anchor.getAttribute("href");
          if (!href || href.length < 2) return;
          const target = document.querySelector(href);
          if (!target) return;
          e.preventDefault();
          lenis.scrollTo(target, { offset: -74 });
        });
      });
    }

    // ------------------------------------------------------------------------
    // 2. Hero Entrance Timeline
    // ------------------------------------------------------------------------
    const heroTl = gsap.timeline({ defaults: { ease: "power3.out" } });

    heroTl
      .from("[data-hero-reveal]", {
        y: 26,
        opacity: 0,
        duration: 0.72,
        stagger: 0.08,
        clearProps: "transform,opacity",
      })
      .from(
        "[data-hero-cat]",
        {
          y: 34,
          scale: 0.9,
          opacity: 0,
          duration: 0.85,
          ease: "back.out(1.65)",
          clearProps: "transform,opacity",
        },
        "-=0.45"
      );

    // Gentle floating motion on the hero cat stage card
    gsap.to(".cat-stage", {
      y: -6,
      duration: 2.8,
      ease: "sine.inOut",
      repeat: -1,
      yoyo: true,
    });

    // ------------------------------------------------------------------------
    // 3. Subtle Parallax on Background Paw / Sparkle Accents
    // ------------------------------------------------------------------------
    document.querySelectorAll("[data-parallax]").forEach((el) => {
      const strength = parseFloat(el.dataset.parallax || "0.12");
      gsap.to(el, {
        y: () => strength * 260,
        ease: "none",
        scrollTrigger: {
          trigger: document.body,
          start: "top top",
          end: "bottom bottom",
          scrub: 0.6,
        },
      });
    });

    // ------------------------------------------------------------------------
    // 4. Section Header & Card Stagger Reveals
    // ------------------------------------------------------------------------
    gsap.utils.toArray("[data-section-reveal]").forEach((el) => {
      gsap.from(el, {
        y: 24,
        opacity: 0,
        duration: 0.65,
        ease: "power2.out",
        clearProps: "transform,opacity",
        scrollTrigger: {
          trigger: el,
          start: "top 86%",
          once: true,
        },
      });
    });

    const coatCards = gsap.utils.toArray(".coat-card");
    if (coatCards.length) {
      gsap.from(coatCards, {
        y: 24,
        scale: 0.94,
        opacity: 0,
        duration: 0.55,
        stagger: 0.055,
        ease: "back.out(1.5)",
        clearProps: "transform,opacity",
        scrollTrigger: {
          trigger: "#coat-grid",
          start: "top 84%",
          once: true,
        },
      });
    }

    const bentoCards = gsap.utils.toArray("[data-bento-reveal]");
    if (bentoCards.length) {
      gsap.from(bentoCards, {
        y: 28,
        opacity: 0,
        duration: 0.65,
        stagger: 0.09,
        ease: "power2.out",
        clearProps: "transform,opacity",
        scrollTrigger: {
          trigger: ".bento-grid",
          start: "top 82%",
          once: true,
        },
      });
    }

    // ------------------------------------------------------------------------
    // 5. Speed Showdown Progress Bars & Animated Counters
    // ------------------------------------------------------------------------
    const speedCard = document.querySelector("[data-speed-card]");
    if (speedCard) {
      ScrollTrigger.create({
        trigger: speedCard,
        start: "top 80%",
        once: true,
        onEnter: () => {
          speedCard.querySelectorAll("[data-bar-width]").forEach((bar, i) => {
            const targetW = parseFloat(bar.dataset.barWidth || "0");
            gsap.to(bar, {
              width: targetW + "%",
              duration: 1.05,
              delay: i * 0.08,
              ease: "power3.out",
            });
          });

          speedCard.querySelectorAll("[data-counter-target]").forEach((el, i) => {
            const targetVal = parseInt(el.dataset.counterTarget || "0", 10);
            const prefix = el.dataset.counterPrefix || "";
            const suffix = el.dataset.counterSuffix || "";
            const counter = { val: 0 };

            gsap.to(counter, {
              val: targetVal,
              duration: 1.05,
              delay: i * 0.08,
              ease: "power2.out",
              onUpdate: () => {
                const rounded = Math.round(counter.val);
                el.textContent = prefix + rounded.toLocaleString("en-US") + suffix;
              },
            });
          });
        },
      });
    }

    // ------------------------------------------------------------------------
    // 6. Subtle Magnetic Hover on Primary Hero CTA Buttons
    // ------------------------------------------------------------------------
    document.querySelectorAll(".magnetic").forEach((btn) => {
      const maxPull = 7;
      btn.addEventListener("pointermove", (e) => {
        const rect = btn.getBoundingClientRect();
        const relX = (e.clientX - (rect.left + rect.width / 2)) / (rect.width / 2);
        const relY = (e.clientY - (rect.top + rect.height / 2)) / (rect.height / 2);
        gsap.to(btn, {
          x: relX * maxPull,
          y: relY * maxPull,
          duration: 0.25,
          ease: "power2.out",
        });
      });

      btn.addEventListener("pointerleave", () => {
        gsap.to(btn, {
          x: 0,
          y: 0,
          duration: 0.45,
          ease: "elastic.out(1, 0.5)",
        });
      });
    });
  });
})();
