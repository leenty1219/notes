---
title: "AVAudioConverterOutputStatus.inputRanDry"
path: /documentation/avfaudio/avaudioconverteroutputstatus/inputrandry
url: https://developer.apple.com/documentation/avfaudio/avaudioconverteroutputstatus/inputrandry
kind: case
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioConverterOutputStatus.inputRanDry

*Case*

A status that indicates the method doesn’t have enough input available to satisfy the request.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case inputRanDry
```

## Discussion

The output buffer contains as much data as the framework can convert.

## See Also

### Interpreting conversion results

- [`AVAudioConverterOutputStatus.haveData`](havedata.md) — A status that indicates that the method returns all of the requested data.
- [`AVAudioConverterOutputStatus.endOfStream`](endofstream.md) — A status that indicates the method reaches the end of the stream, and doesn’t return any data.
- [`AVAudioConverterOutputStatus.error`](error.md) — A status that indicates the method encounters an error.
