---
title: "trailingFrames"
path: /documentation/avfaudio/avaudioconverterprimeinfo/trailingframes
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimeinfo/trailingframes
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# trailingFrames

*Instance Property*

The number of trailing input frames, past the end input frame, the converter requires to perform a high-quality conversion.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var trailingFrames: AVAudioFrameCount
```

## See Also

### Getting frame properties

- [`leadingFrames`](leadingframes.md) — The number of leading (previous) input frames the converter requires to perform a high-quality conversion.
