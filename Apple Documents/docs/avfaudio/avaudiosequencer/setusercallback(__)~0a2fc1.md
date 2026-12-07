---
title: "setUserCallback(_:)"
path: /documentation/avfaudio/avaudiosequencer/setusercallback(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosequencer/setusercallback(_:)
kind: method
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# setUserCallback(_:)

*Instance Method*

Adds a callback that the sequencer calls each time it encounters a user event during playback.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
func setUserCallback(_ userCallback: AVAudioSequencerUserCallback?)
```

## Parameters

- `userCallback`: The user callback that the system calls.

## Discussion

The system calls the same callback for events that occur on any track in the sequencer. Set the callback to `nil` to disable it.

## See Also

### Setting the user callback

- [`AVAudioSequencerUserCallback`](../avaudiosequencerusercallback.md) — A callback the sequencer calls asynchronously during playback when it encounters a user event.
