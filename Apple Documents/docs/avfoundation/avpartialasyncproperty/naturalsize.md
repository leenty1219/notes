---
title: "naturalSize"
path: /documentation/avfoundation/avpartialasyncproperty/naturalsize
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/naturalsize
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# naturalSize

*Type Property*

The natural dimensions of the media data that the track references.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var naturalSize: AVAsyncProperty<Root, CGSize> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

For visual tracks, like video or subtitle tracks, this property value is the natural size of the media. For nonvisual tracks, like audio or chapter tracks, the value is [`zero`](../../corefoundation/cgsize/zero.md).

## See Also

### Loading visual characteristics

- [`preferredTransform`](preferredtransform-90jdn.md) — The track’s transform preference to apply to its visual content during presentation or processing.
