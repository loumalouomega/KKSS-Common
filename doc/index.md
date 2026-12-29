---
layout: home
hero:
  name: KKSS-Common
  text: Shared geometry and numerical tools
  tagline: Rust and WebAssembly kernels for KKSS, CAD, Mesh and Problemtypes. Try the same calculations in Node, a browser or a worker.
  image:
    src: /logo.png
    alt: Three connected mesh cells above KKSS
  actions:
    - theme: brand
      text: Get started
      link: /getting-started
    - theme: alt
      text: Read the port study
      link: /port-study
features:
  - title: Numeric reference values
    details: Check rounding, signed zero, infinities and vector lengths against 31 JavaScript examples.
    link: /compatibility
    linkText: Inspect the cases
  - title: Polygon conventions
    details: See why two area functions can return different numbers for the same rectangle and still be correct.
    link: /compatibility#signed-area
    linkText: Compare the results
  - title: Publishing
    details: See how CI validates the tarball in a clean install and publishes the tested bytes for a matching tag.
    link: /releasing
    linkText: Review the release checks
---
