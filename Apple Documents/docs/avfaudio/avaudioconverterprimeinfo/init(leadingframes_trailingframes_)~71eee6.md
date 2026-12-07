---
title: "init(leadingFrames:trailingFrames:)"
path: /documentation/avfaudio/avaudioconverterprimeinfo/init(leadingframes:trailingframes:)
url: https://developer.apple.com/documentation/avfaudio/avaudioconverterprimeinfo/init(leadingframes:trailingframes:)
kind: init
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(leadingFrames:trailingFrames:)

*Initializer*

Creates a priming information instance with the specified leading and trailing frames.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(leadingFrames: AVAudioFrameCount, trailingFrames: AVAudioFrameCount)
```

## Parameters

- `leadingFrames`: Specifies the number of leading (previous) input frames relative to the start input frame.
- `trailingFrames`: Specifies the number of trailing input frames past the end input frame.

## See Also

### Creating priming information

- [`init()`](init().md) — Creates a priming information instance.
