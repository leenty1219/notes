---
title: "requiresFrameReordering"
path: /documentation/avfoundation/avpartialasyncproperty/requiresframereordering
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/requiresframereordering
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# requiresFrameReordering

*Type Property*

A Boolean value that indicates whether samples in the track may have different presentation and decode timestamps.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var requiresFrameReordering: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading frame-based characteristics

- [`nominalFrameRate`](nominalframerate.md) — The frame rate of the track, in frames per second.
- [`minFrameDuration`](minframeduration.md) — The minimum duration of the track’s frames.
