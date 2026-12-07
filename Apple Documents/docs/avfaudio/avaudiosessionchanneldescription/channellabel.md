---
title: "channelLabel"
path: /documentation/avfaudio/avaudiosessionchanneldescription/channellabel
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionchanneldescription/channellabel
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# channelLabel

*Instance Property*

A description of the physical location of this channel.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var channelLabel: AudioChannelLabel { get }
```

## See Also

### Getting the channel information

- [`channelName`](channelname.md) — The descriptive name for the channel.
- [`channelNumber`](channelnumber.md) — The index of this channel in its owning port’s array of channels.
- [`owningPortUID`](owningportuid.md) — The unique identifier (UID) for this channel’s owning port.
