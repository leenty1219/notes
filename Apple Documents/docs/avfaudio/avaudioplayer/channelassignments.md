---
title: "channelAssignments"
path: /documentation/avfaudio/avaudioplayer/channelassignments
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/channelassignments
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# channelAssignments

*Instance Property*

An array of channel descriptions for the audio player.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var channelAssignments: [AVAudioSessionChannelDescription]? { get set }
```

## Mentioned in

- [Routing audio to specific devices in multidevice sessions](../routing-audio-to-specific-devices-in-multidevice-sessions.md)

## Discussion

The default value for this property is `nil`. When the value is non-`nil`, this array must have the same number of channels the [`numberOfChannels`](numberofchannels.md) property returns. You can use this property to assign output to play to different channels.

## See Also

### Managing audio channels

- [`numberOfChannels`](numberofchannels.md) — The number of audio channels in the player’s audio.
