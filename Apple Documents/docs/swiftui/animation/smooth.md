---
title: "smooth"
path: /documentation/swiftui/animation/smooth
url: https://developer.apple.com/documentation/swiftui/animation/smooth
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# smooth

*Type Property*

A smooth spring animation with a predefined duration and no bounce.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) static var smooth: Animation { get }
```

## See Also

### Getting built-in spring animations

- [`bouncy`](bouncy.md) — A spring animation with a predefined duration and higher amount of bounce.
- [`bouncy(duration:extraBounce:)`](bouncy(duration_extrabounce_)~a91f5a.md) — A spring animation with a predefined duration and higher amount of bounce that can be tuned.
- [`smooth(duration:extraBounce:)`](smooth(duration_extrabounce_)~f5f6f4.md) — A smooth spring animation with a predefined duration and no bounce that can be tuned.
- [`snappy`](snappy.md) — A spring animation with a predefined duration and small amount of bounce that feels more snappy.
- [`snappy(duration:extraBounce:)`](snappy(duration_extrabounce_)~2ee2de.md) — A spring animation with a predefined duration and small amount of bounce that feels more snappy and can be tuned.
