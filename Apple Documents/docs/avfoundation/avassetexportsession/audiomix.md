---
title: "audioMix"
path: /documentation/avfoundation/avassetexportsession/audiomix
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/audiomix
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# audioMix

*Instance Property*

The parameters for audio mixing and an indication of whether to enable nondefault audio mixing for export.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
@NSCopying var audioMix: AVAudioMix? { get set }
```

## Discussion

This value is key-value observable.

## See Also

### Configuring audio output

- [`audioTimePitchAlgorithm`](audiotimepitchalgorithm.md) — A processing algorithm for managing audio pitch for scaled audio edits.
