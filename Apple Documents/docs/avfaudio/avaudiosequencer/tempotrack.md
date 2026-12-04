---
title: "tempoTrack"
path: /documentation/avfaudio/avaudiosequencer/tempotrack
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/tempotrack
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# tempoTrack

*Instance Property*

The track that contains tempo information about the sequence.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var tempoTrack: AVMusicTrack { get }
```

## Discussion

Each sequence has a single tempo track. The framework places all tempo events into this track along with other appropriate events, such as the time signature from a MIDI file.

You can edit the tempo track like any other track. The framework ignores nontempo events in the track.

## See Also

### Getting sequence properties

- [`isPlaying`](isplaying.md) — A Boolean value that indicates whether the sequencer’s player is in a playing state.
- [`rate`](rate.md) — The playback rate of the sequencer’s player.
- [`tracks`](tracks.md) — An array that contains all the tracks in the sequence.
- [`currentPositionInBeats`](currentpositioninbeats.md) — The current playback position, in beats.
- [`currentPositionInSeconds`](currentpositioninseconds.md) — The current playback position, in seconds.
- [`userInfo`](userinfo.md) — A dictionary that contains metadata from a sequence.
- [`AVAudioSequencer.InfoDictionaryKey`](infodictionarykey.md) — Constants that defines metadata keys for a sequencer.
- [`data(withSMPTEResolution:error:)`](data(withsmpteresolution_error_)~95fcfe.md) — Gets a data object that contains the events from the sequence.
- [`AVMusicTimeStampEndOfTrack`](../avmusictimestampendoftrack.md) — A timestamp you use to access all events in a music track through a beat range.
