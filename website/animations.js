(() => {
  "use strict";

  const prefersReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (prefersReduced || !window.gsap) {
    return;
  }

  const gsap = window.gsap;
  if (window.ScrollTrigger) {
    gsap.registerPlugin(window.ScrollTrigger);
  }

  // Smooth scrolling via Lenis when available
  if (window.Lenis) {
    const lenis = new window.Lenis({
      duration: 1.05,
      smoothWheel: true,
    });
    const raf = (time) => {
      lenis.raf(time);
      requestAnimationFrame(raf);
    };
    requestAnimationFrame(raf);
    if (window.ScrollTrigger) {
      lenis.on("scroll", window.ScrollTrigger.update);
    }
  }

  // Gentle idle tail sway & breathing
  let tailTween = gsap.to("#cat-tail", {
    rotation: 7,
    transformOrigin: "126px 112px",
    duration: 1.8,
    yoyo: true,
    repeat: -1,
    ease: "sine.inOut",
  });

  let pawTween = null;

  window.iMewSetMoodMotion = (mood) => {
    if (pawTween) {
      pawTween.kill();
      pawTween = null;
      gsap.set([".cat-paw-typing-l", ".cat-paw-typing-r"], { y: 0 });
    }
    if (tailTween) {
      tailTween.kill();
    }

    if (mood === "working") {
      tailTween = gsap.to("#cat-tail", {
        rotation: 12,
        transformOrigin: "126px 112px",
        duration: 0.45,
        yoyo: true,
        repeat: -1,
        ease: "sine.inOut",
      });
      pawTween = gsap.timeline({ repeat: -1 })
        .to(".cat-paw-typing-l", { y: -4, duration: 0.11, ease: "power1.out" })
        .to(".cat-paw-typing-l", { y: 0, duration: 0.11, ease: "power1.in" })
        .to(".cat-paw-typing-r", { y: -4, duration: 0.11, ease: "power1.out" }, "-=0.06")
        .to(".cat-paw-typing-r", { y: 0, duration: 0.11, ease: "power1.in" });
    } else if (mood === "notification") {
      tailTween = gsap.to("#cat-tail", {
        rotation: 16,
        transformOrigin: "126px 112px",
        duration: 0.25,
        yoyo: true,
        repeat: -1,
        ease: "power1.inOut",
      });
      pawTween = gsap.to("#cat-head-group", {
        y: -4,
        duration: 0.22,
        yoyo: true,
        repeat: 3,
        ease: "power2.out",
      });
    } else if (mood === "complete") {
      tailTween = gsap.to("#cat-tail", {
        rotation: 10,
        transformOrigin: "126px 112px",
        duration: 0.7,
        yoyo: true,
        repeat: -1,
        ease: "sine.inOut",
      });
    } else {
      tailTween = gsap.to("#cat-tail", {
        rotation: mood === "thinking" ? 4 : 7,
        transformOrigin: "126px 112px",
        duration: mood === "thinking" ? 2.4 : 1.8,
        yoyo: true,
        repeat: -1,
        ease: "sine.inOut",
      });
    }
  };

  // Hero entrance (compositor-only, keeps content immediately readable)
  gsap.from(".hero-copy > *, .stage-card", {
    y: 16,
    opacity: 0,
    duration: 0.65,
    stagger: 0.06,
    ease: "power3.out",
    clearProps: "transform,opacity",
  });

  // Scroll-triggered reveals
  if (window.ScrollTrigger) {
    gsap.utils.toArray(".preset-card, .bento-card, .agent-row, .terminal-card").forEach((el) => {
      gsap.from(el, {
        y: 18,
        opacity: 0,
        duration: 0.55,
        ease: "power2.out",
        clearProps: "transform,opacity",
        scrollTrigger: {
          trigger: el,
          start: "top 88%",
          once: true,
        },
      });
    });
  }
})();
