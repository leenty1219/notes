---
title: "AVSpeechSynthesisProviderOutputBlock"
path: /documentation/avfaudio/avspeechsynthesisprovideroutputblock
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisprovideroutputblock
kind: typealias
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVSpeechSynthesisProviderOutputBlock

*Type Alias*

A type that represents the method for sending marker information to the host.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
typealias AVSpeechSynthesisProviderOutputBlock = ([AVSpeechSynthesisMarker], AVSpeechSynthesisProviderRequest) -> Void
```

## Parameters

- `markers`: An array of speech synthesis metadata.
- `speechRequest`: A speech request the system associates with the metadata.

## See Also

### Supplying metadata

- [`speechSynthesisOutputMetadataBlock`](avspeechsynthesisprovideraudiounit/speechsynthesisoutputmetadatablock.md) — A block that subclasses use to send marker information to the host.
