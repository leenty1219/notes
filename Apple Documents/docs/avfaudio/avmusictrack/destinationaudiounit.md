---
title: "destinationAudioUnit"
path: /documentation/avfaudio/avmusictrack/destinationaudiounit
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/destinationaudiounit
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# destinationAudioUnit

*Instance Property*

The audio unit that receives the track’s events.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var destinationAudioUnit: AVAudioUnit? { get set }
```

## Discussion

This property and a [`destinationMIDIEndpoint`](destinationmidiendpoint.md) are mutually exclusive. You must attach the audio to an audio engine to receive events. The track must be part of the [`AVAudioSequencer`](../avaudiosequencer.md) you associate with the same engine. When playing, the track sends it’s events to that [`AVAudioUnit`](../avaudiounit.md). You can’t change the destination audio unit while the track’s sequence is in a playing state.

## See Also

### Configuring the track destinations

- [`destinationMIDIEndpoint`](destinationmidiendpoint.md) — The MIDI endpoint you specify as the track’s target.
