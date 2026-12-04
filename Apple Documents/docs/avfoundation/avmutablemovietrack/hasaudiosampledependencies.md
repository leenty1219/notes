---
title: "hasAudioSampleDependencies"
path: /documentation/avfoundation/avmutablemovietrack/hasaudiosampledependencies
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/hasaudiosampledependencies
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# hasAudioSampleDependencies

*Instance Property*

A Boolean value that indicates whether the track has sample dependencies.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
var hasAudioSampleDependencies: Bool { get }
```

## Discussion

The value is always [`false`](../../swift/false.md) for nonaudible media.

## See Also

### Accessing audible characteristics

- [`preferredVolume`](preferredvolume.md) — The preferred volume for the audible medata data of the track.
