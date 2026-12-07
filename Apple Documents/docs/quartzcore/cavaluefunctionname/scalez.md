---
title: "scaleZ"
path: /documentation/quartzcore/cavaluefunctionname/scalez
url: https://developer.apple.com/documentation/quartzcore/cavaluefunctionname/scalez
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# scaleZ

*Type Property*

A value function that scales by the input value along the z-axis. Animations referencing this value function must provide a single animation value.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
static let scaleZ: CAValueFunctionName
```

## See Also

### Constants

- [`scale`](scale.md) — A value function scales by the input value along all three axis. Animations using this value transform function must provide animation values in an `NSArray` of three `NSNumber` instances that specify the (x, y, z) scale values.
- [`scaleX`](scalex.md) — A value function scales by the input value along the x-axis. Animations referencing this value transform function must provide a single animation value.
- [`scaleY`](scaley.md) — A value function scales by the input value along the y-axis. Animations referencing this value function must provide a single animation value.
