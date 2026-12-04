---
title: "AVAudioEngineManualRenderingStatus.error"
path: /documentation/avfaudio/avaudioenginemanualrenderingstatus/error
url: https://developer.apple.com/documentation/avfaudio/avaudioenginemanualrenderingstatus/error
kind: case
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioEngineManualRenderingStatus.error

*Case*

A problem that occurs during rendering and results in no data returning.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
case error
```

## See Also

### Interpreting rendering results

- [`AVAudioEngineManualRenderingStatus.success`](success.md) — A status that indicates the successful return of the requested data.
- [`AVAudioEngineManualRenderingStatus.insufficientDataFromInputNode`](insufficientdatafrominputnode.md) — A condition that occurs when the input node doesn’t return enough input data to satisfy the render request at the time of the request.
- [`AVAudioEngineManualRenderingStatus.cannotDoInCurrentContext`](cannotdoincurrentcontext.md) — An operation that the system can’t perform under the current conditions.
