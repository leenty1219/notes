---
title: "AVAudioSequencerUserCallback"
path: /documentation/avfaudio/avaudiosequencerusercallback
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencerusercallback
kind: typealias
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAudioSequencerUserCallback

*Type Alias*

A callback the sequencer calls asynchronously during playback when it encounters a user event.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
typealias AVAudioSequencerUserCallback = (AVMusicTrack, Data, AVMusicTimeStamp) -> Void
```

## Parameters

- `track`: The track that contains the user event.
- `userData`: The data used to initialize the user event.
- `timeStamp`: The beat location of the event.

## Discussion

The sequencer delivers this callback asynchronously to the rendering thread on an internal queue. The `userData` this returns is unique to each [`AVMusicUserEvent`](avmusicuserevent.md) instance.

## See Also

### Setting the user callback

- [`setUserCallback(_:)`](avaudiosequencer/setusercallback(__)~0a2fc1.md) — Adds a callback that the sequencer calls each time it encounters a user event during playback.
