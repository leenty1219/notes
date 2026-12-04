---
title: "preferredInputNumberOfChannels"
path: /documentation/avfaudio/avaudiosession/preferredinputnumberofchannels
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/preferredinputnumberofchannels
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# preferredInputNumberOfChannels

*Instance Property*

The preferred number of input channels for the current route.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var preferredInputNumberOfChannels: Int { get }
```

## Discussion

The value of this property indicates the number of channels selected using the [`setPreferredInputNumberOfChannels(_:)`](setpreferredinputnumberofchannels(__)~5c8dc5.md) method.

To determine the actual number of input channels, query the [`inputNumberOfChannels`](inputnumberofchannels.md) property.

## See Also

### Setting the number of input channels

- [`setPreferredInputNumberOfChannels(_:)`](setpreferredinputnumberofchannels(__)~5c8dc5.md) — Sets the preferred number of input channels for the current route.
- [`inputNumberOfChannels`](inputnumberofchannels.md) — The number of audio input channels for the current route.
- [`maximumInputNumberOfChannels`](maximuminputnumberofchannels.md) — The maximum number of input channels available for the current audio route.
