---
title: "preferredTransform"
path: /documentation/avfoundation/avpartialasyncproperty/preferredtransform-90jdn
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/preferredtransform-90jdn
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# preferredTransform

*Type Property*

The track’s transform preference to apply to its visual content during presentation or processing.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var preferredTransform: AVAsyncProperty<Root, CGAffineTransform> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading visual characteristics

- [`naturalSize`](naturalsize.md) — The natural dimensions of the media data that the track references.
