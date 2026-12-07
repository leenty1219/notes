---
title: "AVAudioEngineManualRenderingStatus.success"
path: /documentation/avfaudio/avaudioenginemanualrenderingstatus/success
url: https://developer.apple.com/documentation/avfaudio/avaudioenginemanualrenderingstatus/success
kind: case
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioEngineManualRenderingStatus.success

*Case*

A status that indicates the successful return of the requested data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
case success
```

## See Also

### Interpreting rendering results

- [`AVAudioEngineManualRenderingStatus.error`](error.md) — A problem that occurs during rendering and results in no data returning.
- [`AVAudioEngineManualRenderingStatus.insufficientDataFromInputNode`](insufficientdatafrominputnode.md) — A condition that occurs when the input node doesn’t return enough input data to satisfy the render request at the time of the request.
- [`AVAudioEngineManualRenderingStatus.cannotDoInCurrentContext`](cannotdoincurrentcontext.md) — An operation that the system can’t perform under the current conditions.
