---
title: "AVAudioApplication.MicrophoneInjectionPermission"
path: /documentation/avfaudio/avaudioapplication/microphoneinjectionpermission-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/microphoneinjectionpermission-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioApplication.MicrophoneInjectionPermission

*Enumeration*

Constants that indicate an app’s permission to add audio to calls.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum MicrophoneInjectionPermission
```

## Topics

### Checking permission states

- [`AVAudioApplication.MicrophoneInjectionPermission.serviceDisabled`](microphoneinjectionpermission-swift.enum/servicedisabled.md) — A person disables this service for all apps.
- [`AVAudioApplication.MicrophoneInjectionPermission.undetermined`](microphoneinjectionpermission-swift.enum/undetermined.md) — The app hasn’t requested a person’s permission to add audio to calls.
- [`AVAudioApplication.MicrophoneInjectionPermission.granted`](microphoneinjectionpermission-swift.enum/granted.md) — A person grants the app permission to add audio to calls.
- [`AVAudioApplication.MicrophoneInjectionPermission.denied`](microphoneinjectionpermission-swift.enum/denied.md) — A person denies the app permission to add audio to calls.

### Creating a permission state

- [`init(rawValue:)`](microphoneinjectionpermission-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing microphone injection permission

- [`requestMicrophoneInjectionPermission(completionHandler:)`](requestmicrophoneinjectionpermission(completionhandler_)~6322b7.md) — Requests the app’s permission to add audio to calls.
- [`microphoneInjectionPermission`](microphoneinjectionpermission-swift.property.md) — A value that indicates an app’s permission to add audio to calls.
