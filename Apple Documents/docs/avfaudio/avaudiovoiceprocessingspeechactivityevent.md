---
title: "AVAudioVoiceProcessingSpeechActivityEvent"
path: /documentation/avfaudio/avaudiovoiceprocessingspeechactivityevent
url: https://developer.apple.com/documentation/avfaudio/avaudiovoiceprocessingspeechactivityevent
kind: enum
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# AVAudioVoiceProcessingSpeechActivityEvent

*Enumeration*

Types of speech activity events.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
enum AVAudioVoiceProcessingSpeechActivityEvent
```

## Topics

### Creating an activity event

- [`init(rawValue:)`](avaudiovoiceprocessingspeechactivityevent/init(rawvalue_)~856649.md)

### Identifying activity events

- [`AVAudioVoiceProcessingSpeechActivityEvent.started`](avaudiovoiceprocessingspeechactivityevent/started.md) — Indicates the start of speech activity.
- [`AVAudioVoiceProcessingSpeechActivityEvent.ended`](avaudiovoiceprocessingspeechactivityevent/ended.md) — Indicates the end of speech activity.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling muted speech events

- [`setMutedSpeechActivityEventListener(_:)`](avaudioinputnode/setmutedspeechactivityeventlistener(__)~401dbd.md)
