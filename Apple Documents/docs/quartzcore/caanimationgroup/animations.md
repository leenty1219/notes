---
title: "animations"
path: /documentation/quartzcore/caanimationgroup/animations
url: https://developer.apple.com/documentation/quartzcore/caanimationgroup/animations
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# animations

*Instance Property*

An array of `CAAnimation` objects to be evaluated in the time space of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var animations: [CAAnimation]? { get set }
```

## Discussion

The animations run concurrently in the receiver’s time space.

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)
