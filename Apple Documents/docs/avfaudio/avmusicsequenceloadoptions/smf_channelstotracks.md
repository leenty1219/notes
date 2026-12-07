---
title: "smf_ChannelsToTracks"
path: /documentation/avfaudio/avmusicsequenceloadoptions/smf_channelstotracks
url: https://developer.apple.com/documentation/avfaudio/avmusicsequenceloadoptions/smf_channelstotracks
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# smf_ChannelsToTracks

*Type Property*

An option that represents data on different MIDI channels mapped to multiple tracks.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var smf_ChannelsToTracks: AVMusicSequenceLoadOptions { get }
```

## Discussion

The MIDI sequence contains a tempo track, one track for each MIDI channel in the SMF, and one track (the last track) for `SysEx` and `MetaEvents`.
