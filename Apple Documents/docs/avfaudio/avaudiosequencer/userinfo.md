---
title: "userInfo"
path: /documentation/avfaudio/avaudiosequencer/userinfo
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/userinfo
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# userInfo

*Instance Property*

A dictionary that contains metadata from a sequence.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var userInfo: [String : Any] { get }
```

## Discussion

This property contains one or more of the values from [`AVAudioSequencer.InfoDictionaryKey`](infodictionarykey.md).

## See Also

### Getting sequence properties

- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the sequencer’s player is in a playing state.
- [`rate`](rate.md) — The playback rate of the sequencer’s player.
- [`tracks`](tracks.md) — An array that contains all the tracks in the sequence.
- [`currentPositionInBeats`](currentpositioninbeats.md) — The current playback position, in beats.
- [`currentPositionInSeconds`](currentpositioninseconds.md) — The current playback position, in seconds.
- [`tempoTrack`](tempotrack.md) — The track that contains tempo information about the sequence.
- [`AVAudioSequencer.InfoDictionaryKey`](infodictionarykey.md) — Constants that defines metadata keys for a sequencer.
- [`data(withSMPTEResolution:error:)`](data(withsmpteresolution_error_)~95fcfe.md) — Gets a data object that contains the events from the sequence.
- [`AVMusicTimeStampEndOfTrack`](../avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.
