---
title: "CIPlugInRegistration"
path: /documentation/coreimage/cipluginregistration
url: https://developer.apple.com/documentation/coreimage/cipluginregistration
kind: protocol
module: Core Image
platforms: "macOS"
---

# CIPlugInRegistration

*Protocol*

The interface for loading Core Image image units.

**Availability:** macOS

```swift
protocol CIPlugInRegistration
```

## Overview

The principal class of an image unit—a loadable bundle containing custom Core Image filters for macOS—must support this protocol.

## Topics

### Initializing Plug-ins

- [`load(_:)`](cipluginregistration/load(__)~26c0d3.md) — Loads and initializes an image unit, performing custom tasks as needed.

## See Also

### Image Units

- [`CIPlugIn`](ciplugin.md) — The mechanism for loading image units in macOS.
- [`CIFilterGenerator`](cifiltergenerator.md) — An object that creates and configures chains of individual image filters.
- [`CIFilterConstructor`](cifilterconstructor.md) — A general interface for objects that produce filters.
