---
title: "scale"
path: /documentation/quartzcore/cavaluefunctionname/scale
url: https://developer.apple.com/documentation/quartzcore/cavaluefunctionname/scale
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# scale

*Type Property*

A value function scales by the input value along all three axis. Animations using this value transform function must provide animation values in an `NSArray` of three `NSNumber` instances that specify the (x, y, z) scale values.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
static let scale: CAValueFunctionName
```

## See Also

### Constants

- [`scaleX`](scalex.md) — A value function scales by the input value along the x-axis. Animations referencing this value transform function must provide a single animation value.
- [`scaleY`](scaley.md) — A value function scales by the input value along the y-axis. Animations referencing this value function must provide a single animation value.
- [`scaleZ`](scalez.md) — A value function that scales by the input value along the z-axis. Animations referencing this value function must provide a single animation value.
