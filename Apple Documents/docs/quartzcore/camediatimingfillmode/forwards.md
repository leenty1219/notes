---
title: "forwards"
path: /documentation/quartzcore/camediatimingfillmode/forwards
url: https://developer.apple.com/documentation/quartzcore/camediatimingfillmode/forwards
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# forwards

*Type Property*

The receiver remains visible in its final state when the animation is completed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
static let forwards: CAMediaTimingFillMode
```

## See Also

### Constants

- [`removed`](removed.md) — The receiver is removed from the presentation when the animation is completed.
- [`backwards`](backwards.md) — The receiver clamps values before zero to zero when the animation is completed.
- [`both`](both.md) — The receiver clamps values at both ends of the object’s time space
