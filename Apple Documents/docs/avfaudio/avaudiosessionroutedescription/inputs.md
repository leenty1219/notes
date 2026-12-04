---
title: "inputs"
path: /documentation/avfaudio/avaudiosessionroutedescription/inputs
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionroutedescription/inputs
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputs

*Instance Property*

An array of audio input port descriptions.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var inputs: [AVAudioSessionPortDescription] { get }
```

## Discussion

This property contains an array of [`AVAudioSessionPortDescription`](../avaudiosessionportdescription.md) objects representing the audio inputs associated with the current audio route for a session.

## See Also

### Getting the route’s ports

- [`outputs`](outputs.md) — An array of audio output port descriptions.
