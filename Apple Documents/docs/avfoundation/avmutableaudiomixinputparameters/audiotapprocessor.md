---
title: "audioTapProcessor"
path: /documentation/avfoundation/avmutableaudiomixinputparameters/audiotapprocessor
url: https://developer.apple.com/documentation/avfoundation/avmutableaudiomixinputparameters/audiotapprocessor
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# audioTapProcessor

*Instance Property*

The audio processing tap associated with the track.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var audioTapProcessor: MTAudioProcessingTap? { get set }
```

## Discussion

You can use this property to associate an audio tap with the audio track. You can use the audio tap to access the audio data before it is played, read, or exported.
