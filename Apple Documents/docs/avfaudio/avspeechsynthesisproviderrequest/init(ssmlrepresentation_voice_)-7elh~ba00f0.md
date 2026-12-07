---
title: "init(ssmlRepresentation:voice:)"
path: /documentation/avfaudio/avspeechsynthesisproviderrequest/init(ssmlrepresentation:voice:)-7elh
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisproviderrequest/init(ssmlrepresentation:voice:)-7elh
kind: init
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(ssmlRepresentation:voice:)

*Initializer*

Creates a request with a voice and a description.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(ssmlRepresentation text: String, voice: AVSpeechSynthesisProviderVoice)
```

## Parameters

- `text`: The description of the text to synthesize.
- `voice`: The voice to use in the speech request.
