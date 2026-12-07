---
title: "attitude"
path: /documentation/coremotion/cmdevicemotion/attitude
url: https://developer.apple.com/documentation/coremotion/cmdevicemotion/attitude
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# attitude

*Instance Property*

The attitude of the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var attitude: CMAttitude { get }
```

## Discussion

A [`CMAttitude`](../cmattitude.md) object represents a measurement of attitude—that is, the orientation of a body relative to a given frame of reference.

## See Also

### Related Documentation

- [Event Handling Guide for UIKit Apps](https://developer.apple.com/library/archive/documentation/EventHandling/Conceptual/EventHandlingiPhoneOS/index.html?language=swift#//apple_ref/doc/uid/TP40009541)

### Getting Attitude and Rotation Rate

- [`rotationRate`](rotationrate.md) — The rotation rate of the device.
