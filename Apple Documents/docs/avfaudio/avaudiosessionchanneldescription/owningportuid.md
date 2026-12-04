---
title: "owningPortUID"
path: /documentation/avfaudio/avaudiosessionchanneldescription/owningportuid
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionchanneldescription/owningportuid
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# owningPortUID

*Instance Property*

The unique identifier (UID) for this channel’s owning port.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var owningPortUID: String { get }
```

## Discussion

You can use the value of this property along with the value of the [`channelNumber`](channelnumber.md) property to communicate with specific hardware channels.

## See Also

### Getting the channel information

- [`channelName`](channelname.md) — The descriptive name for the channel.
- [`channelNumber`](channelnumber.md) — The index of this channel in its owning port’s array of channels.
- [`channelLabel`](channellabel.md) — A description of the physical location of this channel.
