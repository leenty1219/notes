---
title: "AVAudioSession.PromptStyle"
path: /documentation/avfaudio/avaudiosession/promptstyle-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/promptstyle-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.PromptStyle

*Enumeration*

Constants that indicate the prompt style to use.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum PromptStyle
```

## Topics

### Creating a prompt style

- [`init(rawValue:)`](promptstyle-swift.enum/init(rawvalue_)~856649.md)

### Identifying prompt styles

- [`AVAudioSession.PromptStyle.none`](promptstyle-swift.enum/none.md) — Your app shouldn’t issue prompts at this time.
- [`AVAudioSession.PromptStyle.short`](promptstyle-swift.enum/short.md) — Your app should issue short, nonverbal prompts.
- [`AVAudioSession.PromptStyle.normal`](promptstyle-swift.enum/normal.md) — Your app may use long, verbal prompts.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the audio prompt style

- [`promptStyle`](promptstyle-swift.property.md) — A hint to audio sessions that use voice prompt mode to alter the type of prompts they issue in response to other system audio, such as Siri and phone calls.
