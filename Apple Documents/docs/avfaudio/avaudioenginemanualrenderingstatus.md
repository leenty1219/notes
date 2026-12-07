---
title: "AVAudioEngineManualRenderingStatus"
path: /documentation/avfaudio/avaudioenginemanualrenderingstatus
url: https://developer.apple.com/documentation/avfaudio/avaudioenginemanualrenderingstatus
kind: enum
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioEngineManualRenderingStatus

*Enumeration*

Status codes that return from the render call to the engine operating in manual rendering mode.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum AVAudioEngineManualRenderingStatus
```

## Topics

### Creating a rendering status

- [`init(rawValue:)`](avaudioenginemanualrenderingstatus/init(rawvalue_)~856649.md)

### Interpreting rendering results

- [`AVAudioEngineManualRenderingStatus.error`](avaudioenginemanualrenderingstatus/error.md) — A problem that occurs during rendering and results in no data returning.
- [`AVAudioEngineManualRenderingStatus.success`](avaudioenginemanualrenderingstatus/success.md) — A status that indicates the successful return of the requested data.
- [`AVAudioEngineManualRenderingStatus.insufficientDataFromInputNode`](avaudioenginemanualrenderingstatus/insufficientdatafrominputnode.md) — A condition that occurs when the input node doesn’t return enough input data to satisfy the render request at the time of the request.
- [`AVAudioEngineManualRenderingStatus.cannotDoInCurrentContext`](avaudioenginemanualrenderingstatus/cannotdoincurrentcontext.md) — An operation that the system can’t perform under the current conditions.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Rendering audio manually

- [`enableManualRenderingMode(_:format:maximumFrameCount:)`](avaudioengine/enablemanualrenderingmode(__format_maximumframecount_)~b9631f.md) — Sets the engine to operate in manual rendering mode with the render format and maximum frame count you specify.
- [`AVAudioEngineManualRenderingMode`](avaudioenginemanualrenderingmode.md) — The two modes for manual rendering.
- [`disableManualRenderingMode()`](avaudioengine/disablemanualrenderingmode().md) — Sets the engine to render to or from an audio device.
- [`renderOffline(_:to:)`](avaudioengine/renderoffline(__to_)~4eb48f.md) — Makes a render call to the engine operating in the offline manual rendering mode.
- [`AVAudioEngineManualRenderingError`](avaudioenginemanualrenderingerror.md) — Constants that describe error codes that the framework returns from manual rendering mode methods.
