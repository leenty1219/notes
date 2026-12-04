---
title: "location"
path: /documentation/avfaudio/avaudiosessiondatasourcedescription/location
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondatasourcedescription/location
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# location

*Instance Property*

The location of the data source on the device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var location: AVAudioSession.Location? { get }
```

## Discussion

This property returns `nil` if the data source’s location isn’t known.

## See Also

### Retrieving the data source location

- [`AVAudioSession.Location`](../avaudiosession/location.md) — Constants that describe the location of the data source on device.
