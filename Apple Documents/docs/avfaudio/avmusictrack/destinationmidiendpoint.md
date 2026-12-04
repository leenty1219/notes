---
title: "destinationMIDIEndpoint"
path: /documentation/avfaudio/avmusictrack/destinationmidiendpoint
url: https://developer.apple.com/documentation/avfaudio/avmusictrack/destinationmidiendpoint
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# destinationMIDIEndpoint

*Instance Property*

The MIDI endpoint you specify as the track’s target.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var destinationMIDIEndpoint: MIDIEndpointRef { get set }
```

## Discussion

This property and a [`destinationAudioUnit`](destinationaudiounit.md) are mutually exclusive. Setting this property removes the track’s reference to an [`AVAudioUnit`](../avaudiounit.md) destination. When playing, the track sends events to the MIDI endpoint. For more information, see [`MIDIDestinationCreate(_:_:_:_:_:)`](../../coremidi/mididestinationcreate(__________)~fb4a45.md). You can’t change the endpoint while the track’s sequence is in a playing state.

## See Also

### Configuring the track destinations

- [`destinationAudioUnit`](destinationaudiounit.md) — The audio unit that receives the track’s events.
