---
title: "AVAudioPlayerNodeCompletionCallbackType.dataRendered"
path: /documentation/avfaudio/avaudioplayernodecompletioncallbacktype/datarendered
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernodecompletioncallbacktype/datarendered
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioPlayerNodeCompletionCallbackType.dataRendered

*Case*

A completion handler that indicates the player renders the buffer or file data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case dataRendered
```

## Discussion

This case doesn’t account for any signal processing latencies downstream of the player in the engine.

## See Also

### Choosing a callback type

- [`AVAudioPlayerNodeCompletionCallbackType.dataConsumed`](dataconsumed.md) — A completion handler that indicates the player consumes the buffer or file data.
- [`AVAudioPlayerNodeCompletionCallbackType.dataPlayedBack`](dataplayedback.md) — A completion handler that indicates the player finishes the buffer or file data.
