---
title: "AVAudioSessionActivationOptions"
path: /documentation/avfaudio/avaudiosessionactivationoptions
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionactivationoptions
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioSessionActivationOptions

*Structure*

Constants that describe the options to pass when activating the audio session.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAudioSessionActivationOptions
```

## Topics

### Creating an activation option

- [`init(rawValue:)`](avaudiosessionactivationoptions/init(rawvalue_)~856649.md) — Creates an activation-options set from a raw bitmask.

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

### Activating and deactivating the session

- [`setActive(_:options:)`](avaudiosession/setactive(__options_)~858ed2.md) — Activates or deactivates your app’s audio session using the specified options.
- [`activate(options:completionHandler:)`](avaudiosession/activate(options_completionhandler_)~d95af2.md) — Activates an audio session asynchronously.
- [`deactivate(options:completionHandler:)`](avaudiosession/deactivate(options_completionhandler_)~8d1d3a.md) — Deactivates the audio session asynchronously.
- [`AVAudioSessionDeactivationOptions`](avaudiosessiondeactivationoptions.md) — Options for deactivating an AVAudioSession
