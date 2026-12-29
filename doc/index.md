---
layout: home
hero:
  name: KKSS-Common
  text: Shared geometry and numerical tools
  tagline: Compare how KKSS, CAD, Mesh and Problemtypes handle the same engineering calculations before moving them to Rust and WebAssembly.
  image:
    src: /logo.png
    alt: Three connected mesh cells above KKSS
  actions:
    - theme: brand
      text: Run the checks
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
  - title: Release plan
    details: Review the proposed Rust library and npm adapter, including the checks required before consumers switch.
    link: /port-study#distribution-and-cutover
    linkText: Review the plan
---
