---
title: "AVAudioEngineManualRenderingError"
path: /documentation/avfaudio/avaudioenginemanualrenderingerror
url: https://developer.apple.com/documentation/avfaudio/avaudioenginemanualrenderingerror
kind: enum
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioEngineManualRenderingError

*Enumeration*

Constants that describe error codes that the framework returns from manual rendering mode methods.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum AVAudioEngineManualRenderingError
```

## Topics

### Creating a rendering error

- [`init(rawValue:)`](avaudioenginemanualrenderingerror/init(rawvalue_)~856649.md)

### Identifying rendering errors

- [`AVAudioEngineManualRenderingError.initialized`](avaudioenginemanualrenderingerror/initialized.md) — An operation that the system can’t perform because the engine is still running.
- [`AVAudioEngineManualRenderingError.invalidMode`](avaudioenginemanualrenderingerror/invalidmode.md) — An operation the system can’t perform because the engine isn’t in manual rendering mode or the right variant of it.
- [`AVAudioEngineManualRenderingError.notRunning`](avaudioenginemanualrenderingerror/notrunning.md) — An operation the system can’t perform because the engine isn’t running.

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
- [`AVAudioEngineManualRenderingStatus`](avaudioenginemanualrenderingstatus.md) — Status codes that return from the render call to the engine operating in manual rendering mode.
