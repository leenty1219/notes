---
title: "preferredOutputNumberOfChannels"
path: /documentation/avfaudio/avaudiosession/preferredoutputnumberofchannels
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/preferredoutputnumberofchannels
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# preferredOutputNumberOfChannels

*Instance Property*

The preferred number of output channels for the current route.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var preferredOutputNumberOfChannels: Int { get }
```

## Discussion

The value of this property indicates the preferred number of output channels selected using the [`setPreferredOutputNumberOfChannels(_:)`](setpreferredoutputnumberofchannels(__)~c2e3ae.md) method.

To determine the actual number of channels, query the [`outputNumberOfChannels`](outputnumberofchannels.md) property.

## See Also

### Setting the number of output channels

- [`setPreferredOutputNumberOfChannels(_:)`](setpreferredoutputnumberofchannels(__)~c2e3ae.md) — Sets the preferred number of output channels for the current route.
- [`outputNumberOfChannels`](outputnumberofchannels.md) — The number of audio output channels.
- [`maximumOutputNumberOfChannels`](maximumoutputnumberofchannels.md) — The maximum number of output channels available for the current audio route.
