---
title: "hasAudioSampleDependencies"
path: /documentation/avfoundation/avpartialasyncproperty/hasaudiosampledependencies
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/hasaudiosampledependencies
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# hasAudioSampleDependencies

*Type Property*

A Boolean value that indicates whether the track has sample dependencies.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var hasAudioSampleDependencies: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

The value is always [`false`](../../swift/false.md) for nonaudible media.

## See Also

### Loading audible characteristics

- [`preferredVolume`](preferredvolume-8q2yt.md) — The track’s volume preference for playing its audible media.
