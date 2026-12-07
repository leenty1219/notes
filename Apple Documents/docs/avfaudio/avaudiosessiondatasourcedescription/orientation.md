---
title: "orientation"
path: /documentation/avfaudio/avaudiosessiondatasourcedescription/orientation
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondatasourcedescription/orientation
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orientation

*Instance Property*

The orientation of the data source relative to the device’s natural orientation.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var orientation: AVAudioSession.Orientation? { get }
```

## Discussion

This property returns `nil` if the data source’s orientation isn’t known.

## See Also

### Retrieving the data source orientation

- [`AVAudioSession.Orientation`](../avaudiosession/orientation.md) — Constants that indicate the directions in which a data source can point, relative to the device’s natural orientation.
