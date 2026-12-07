---
title: "inputNumberOfChannels"
path: /documentation/avfaudio/avaudiosession/inputnumberofchannels
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/inputnumberofchannels
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputNumberOfChannels

*Instance Property*

The number of audio input channels for the current route.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var inputNumberOfChannels: Int { get }
```

## Discussion

You can observe changes to the value of this property by using key-value observing. For more information, see [Using Key-Value Observing in Swift](../../swift/using-key-value-observing-in-swift.md).

## See Also

### Setting the number of input channels

- [`preferredInputNumberOfChannels`](preferredinputnumberofchannels.md) — The preferred number of input channels for the current route.
- [`setPreferredInputNumberOfChannels(_:)`](setpreferredinputnumberofchannels(__)~5c8dc5.md) — Sets the preferred number of input channels for the current route.
- [`maximumInputNumberOfChannels`](maximuminputnumberofchannels.md) — The maximum number of input channels available for the current audio route.
