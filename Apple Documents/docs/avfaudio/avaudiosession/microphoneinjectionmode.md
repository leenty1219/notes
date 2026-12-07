---
title: "AVAudioSession.MicrophoneInjectionMode"
path: /documentation/avfaudio/avaudiosession/microphoneinjectionmode
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/microphoneinjectionmode
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.MicrophoneInjectionMode

*Enumeration*

The modes of injecting audio into another app’s input stream.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum MicrophoneInjectionMode
```

## Overview

Apps can state their intent to mix synthesized speech into another app’s input stream. Accessibility apps can use this feature to implement augmentative and alternative communication systems that enable people with disabilities to communicate using synthesized speech.

> **Note**
>
> When a person mutes audio input, the system also mutes microphone injection.

## Topics

### Creating an injection mode

- [`init(rawValue:)`](microphoneinjectionmode/init(rawvalue_)~856649.md)

### Choosing an injection mode

- [`AVAudioSession.MicrophoneInjectionMode.none`](microphoneinjectionmode/none.md) — A mode that indicates not to use spoken audio injection.
- [`AVAudioSession.MicrophoneInjectionMode.spokenAudio`](microphoneinjectionmode/spokenaudio.md) — A mode that indicates to inject spoken audio, like synthesized speech, along with microphone audio.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enabling adding audio to calls

- [`isMicrophoneInjectionAvailable`](ismicrophoneinjectionavailable.md) — A Boolean value that indicates whether microphone injection is available.
- [`preferredMicrophoneInjectionMode`](preferredmicrophoneinjectionmode.md) — The preferred mode of injecting audio into another app’s input stream.
- [`setPreferredMicrophoneInjectionMode(_:)`](setpreferredmicrophoneinjectionmode(__)~4d1da2.md) — Sets the preferred mode of injecting audio into another app’s input stream.
- [`microphoneInjectionCapabilitiesChangeNotification`](microphoneinjectioncapabilitieschangenotification.md) — A notification the system posts when its capability to inject audio into an input stream changes.
