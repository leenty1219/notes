---
title: "isLoaded"
path: /documentation/foundation/bundle/isloaded
url: https://developer.apple.com/documentation/foundation/bundle/isloaded
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isLoaded

*Instance Property*

The load status of a bundle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isLoaded: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the bundle’s code is currently loaded, otherwise [`false`](../../swift/false.md).

## See Also

### Loading code from a bundle

- [`executableArchitectures`](executablearchitectures.md) — An array of numbers indicating the architecture types supported by the bundle’s executable.
- [`preflight()`](preflight().md) — Returns a Boolean value indicating whether the bundle’s executable code could be loaded successfully.
- [`load()`](load().md) — Dynamically loads the bundle’s executable code into a running program, if the code has not already been loaded.
- [`loadAndReturnError()`](loadandreturnerror().md) — Loads the bundle’s executable code and returns any errors.
- [`unload()`](unload().md) — Unloads the code associated with the receiver.
- [Mach-O Architecture](../1495005-mach-o-architecture.md) — Constants that describe the CPU types that a bundle’s executable code supports.
