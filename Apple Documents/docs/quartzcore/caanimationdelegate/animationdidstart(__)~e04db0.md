---
title: "animationDidStart(_:)"
path: /documentation/quartzcore/caanimationdelegate/animationdidstart(_:)
url: https://developer.apple.com/documentation/quartzcore/caanimationdelegate/animationdidstart(_:)
kind: method
module: Core Animation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# animationDidStart(_:)

*Instance Method*

Tells the delegate the animation has started.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
optional func animationDidStart(_ anim: CAAnimation)
```

## Parameters

- `anim`: The [`CAAnimation`](../caanimation.md) object that has started.

## See Also

### Customizing Start and Stop Times

- [`animationDidStop(_:finished:)`](animationdidstop(__finished_)~6f2002.md) — Tells the delegate the animation has ended.
