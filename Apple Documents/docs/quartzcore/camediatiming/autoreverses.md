---
title: "autoreverses"
path: /documentation/quartzcore/camediatiming/autoreverses
url: https://developer.apple.com/documentation/quartzcore/camediatiming/autoreverses
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# autoreverses

*Instance Property*

Determines if the receiver plays in the reverse upon completion.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var autoreverses: Bool { get set }
```

## Discussion

When [`true`](../../swift/true.md), the receiver plays backwards after playing forwards. Defaults to [`false`](../../swift/false.md).

## See Also

### Playback Modes

- [`fillMode`](fillmode.md) — Determines if the receiver’s presentation is frozen or removed once its active duration has completed.
