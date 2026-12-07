---
title: "AVAudioPlayerNodeBufferOptions"
path: /documentation/avfaudio/avaudioplayernodebufferoptions
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernodebufferoptions
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioPlayerNodeBufferOptions

*Structure*

The buffer options that control the playback scheduling.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudioPlayerNodeBufferOptions
```

## Topics

### Creating a buffer option

- [`init(rawValue:)`](avaudioplayernodebufferoptions/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard buffer options

- [`loops`](avaudioplayernodebufferoptions/loops.md) — An option that indicates the buffer loops indefinitely.
- [`interrupts`](avaudioplayernodebufferoptions/interrupts.md) — An option that indicates the buffer interrupts any buffer in a playing state.
- [`interruptsAtLoop`](avaudioplayernodebufferoptions/interruptsatloop.md) — An option that indicates the buffer interrupts any buffer in a playing state at its loop point.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Scheduling buffers

- [`scheduleBuffer(_:at:options:completionHandler:)`](avaudioplayernode/schedulebuffer(__at_options_completionhandler_)~776528.md) — Schedules the playing samples from an audio buffer at the time and playback options you specify.
- [`scheduleBuffer(_:completionHandler:)`](avaudioplayernode/schedulebuffer(__completionhandler_)~f0de75.md) — Schedules the playing samples from an audio buffer.
- [`scheduleBuffer(_:at:options:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__at_options_completioncallbacktype_completionhandler_)~6bfe0f.md) — Schedules the playing samples from an audio buffer with the playback options you specify.
- [`scheduleBuffer(_:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__completioncallbacktype_completionhandler_)~919b5b.md) — Schedules the playing samples from an audio buffer with the callback option you specify.
- [`scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__attime_options_completioncallbacktype_completionhandler_)-3ewd3~16e2c8.md) — Schedules playing samples from an audio buffer.
- [`scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__attime_options_completioncallbacktype_completionhandler_)-81qje~2a17c8.md) — Schedules playing samples from a read-only audio buffer.
