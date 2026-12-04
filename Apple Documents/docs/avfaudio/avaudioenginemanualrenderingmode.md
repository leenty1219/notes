---
title: "AVAudioEngineManualRenderingMode"
path: /documentation/avfaudio/avaudioenginemanualrenderingmode
url: https://developer.apple.com/documentation/avfaudio/avaudioenginemanualrenderingmode
kind: enum
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioEngineManualRenderingMode

*Enumeration*

The two modes for manual rendering.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum AVAudioEngineManualRenderingMode
```

## Overview

By default, the engine connects to an audio device and automatically renders in real time. You can configure it to operate in manual rendering mode, where it doesn’t have a connection to an audio device and renders in response to requests from the client.

## Topics

### Creating a rendering mode

- [`init(rawValue:)`](avaudioenginemanualrenderingmode/init(rawvalue_)~856649.md)

### Choosing a rendering mode

- [`AVAudioEngineManualRenderingMode.offline`](avaudioenginemanualrenderingmode/offline.md) — An engine that operates in an offline mode.
- [`AVAudioEngineManualRenderingMode.realtime`](avaudioenginemanualrenderingmode/realtime.md) — An engine that operates under real-time constraints and doesn’t make blocking calls while rendering.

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
- [`disableManualRenderingMode()`](avaudioengine/disablemanualrenderingmode().md) — Sets the engine to render to or from an audio device.
- [`renderOffline(_:to:)`](avaudioengine/renderoffline(__to_)~4eb48f.md) — Makes a render call to the engine operating in the offline manual rendering mode.
- [`AVAudioEngineManualRenderingStatus`](avaudioenginemanualrenderingstatus.md) — Status codes that return from the render call to the engine operating in manual rendering mode.
- [`AVAudioEngineManualRenderingError`](avaudioenginemanualrenderingerror.md) — Constants that describe error codes that the framework returns from manual rendering mode methods.
