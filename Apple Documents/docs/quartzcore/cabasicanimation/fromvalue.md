---
title: "fromValue"
path: /documentation/quartzcore/cabasicanimation/fromvalue
url: https://developer.apple.com/documentation/quartzcore/cabasicanimation/fromvalue
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# fromValue

*Instance Property*

Defines the value the receiver uses to start interpolation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var fromValue: Any? { get set }
```

## Discussion

See [Setting Interpolation Values](../cabasicanimation.md#Setting-Interpolation-Values) for details on how `fromValue` interacts with the other interpolation values.

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)

### Interpolation values

- [`toValue`](tovalue.md) — Defines the value the receiver uses to end interpolation.
- [`byValue`](byvalue.md) — Defines the value the receiver uses to perform relative interpolation.
