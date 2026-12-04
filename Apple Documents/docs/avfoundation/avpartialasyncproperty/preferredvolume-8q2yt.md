---
title: "preferredVolume"
path: /documentation/avfoundation/avpartialasyncproperty/preferredvolume-8q2yt
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/preferredvolume-8q2yt
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# preferredVolume

*Type Property*

The track’s volume preference for playing its audible media.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var preferredVolume: AVAsyncProperty<Root, Float> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

The preferred volume for an audio track is typically, but not always, `1.0`. For nonaudible tracks, the value is `0.0`.

## See Also

### Loading audible characteristics

- [`hasAudioSampleDependencies`](hasaudiosampledependencies.md) — A Boolean value that indicates whether the track has sample dependencies.
