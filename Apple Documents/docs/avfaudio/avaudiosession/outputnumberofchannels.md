---
title: "outputNumberOfChannels"
path: /documentation/avfaudio/avaudiosession/outputnumberofchannels
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/outputnumberofchannels
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputNumberOfChannels

*Instance Property*

The number of audio output channels.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var outputNumberOfChannels: Int { get }
```

## Discussion

You can observe changes to the value of this property using key-value observice. For more information, see [Using Key-Value Observing in Swift](../../swift/using-key-value-observing-in-swift.md).

## See Also

### Setting the number of output channels

- [`preferredOutputNumberOfChannels`](preferredoutputnumberofchannels.md) — The preferred number of output channels for the current route.
- [`setPreferredOutputNumberOfChannels(_:)`](setpreferredoutputnumberofchannels(__)~c2e3ae.md) — Sets the preferred number of output channels for the current route.
- [`maximumOutputNumberOfChannels`](maximumoutputnumberofchannels.md) — The maximum number of output channels available for the current audio route.
