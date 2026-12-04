---
title: "fillMode"
path: /documentation/quartzcore/camediatiming/fillmode
url: https://developer.apple.com/documentation/quartzcore/camediatiming/fillmode
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# fillMode

*Instance Property*

Determines if the receiver’s presentation is frozen or removed once its active duration has completed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var fillMode: CAMediaTimingFillMode { get set }
```

## Discussion

The possible values are described in [Fill Modes](../fill-modes.md). The default is [`removed`](../camediatimingfillmode/removed.md).

## See Also

### Playback Modes

- [`autoreverses`](autoreverses.md) — Determines if the receiver plays in the reverse upon completion.
