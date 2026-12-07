---
title: "leadingFrames"
path: /documentation/avfaudio/avaudioconverterprimeinfo/leadingframes
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimeinfo/leadingframes
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# leadingFrames

*Instance Property*

The number of leading (previous) input frames the converter requires to perform a high-quality conversion.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var leadingFrames: AVAudioFrameCount
```

## See Also

### Getting frame properties

- [`trailingFrames`](trailingframes.md) — The number of trailing input frames, past the end input frame, the converter requires to perform a high-quality conversion.
