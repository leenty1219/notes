---
title: "options"
path: /documentation/avfoundation/avcontentkeyspecifier/options
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyspecifier/options
kind: property
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# options

*Instance Property*

A dictionary of options with which you initialized the specifier.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
var options: [String : any Sendable] { get }
```

## See Also

### Inspecting a specifier

- [`identifier`](identifier.md) — The container and protocol-specific key identifier.
- [`keySystem`](keysystem.md) — The key system that generates content keys.
