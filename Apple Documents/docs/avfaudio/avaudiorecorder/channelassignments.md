---
title: "channelAssignments"
path: /documentation/avfaudio/avaudiorecorder/channelassignments
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/channelassignments
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# channelAssignments

*Instance Property*

An array of channel descriptions associated with the audio recorder.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
var channelAssignments: [AVAudioSessionChannelDescription]? { get set }
```

## Mentioned in

- [Routing audio to specific devices in multidevice sessions](../routing-audio-to-specific-devices-in-multidevice-sessions.md)

## Discussion

The default value of this property is `nil`. When the value is non-`nil`, this value must have the same number of channels as defined in the [`settings`](settings.md) property for the [`AVNumberOfChannelsKey`](../avnumberofchannelskey.md) value. Use this property to help record specific audio channels.
