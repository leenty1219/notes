---
title: "AVAudioApplication.recordPermission"
path: /documentation/avfaudio/avaudioapplication/recordpermission-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/recordpermission-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioApplication.recordPermission

*Enumeration*

Constants that indicate the app’s permission to record audio.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum recordPermission
```

## Topics

### Creating a permission state

- [`init(rawValue:)`](recordpermission-swift.enum/init(rawvalue_)~856649.md)

### Checking permission states

- [`AVAudioApplication.recordPermission.undetermined`](recordpermission-swift.enum/undetermined.md) — Indicates the app hasn’t requested recording permission.
- [`AVAudioApplication.recordPermission.granted`](recordpermission-swift.enum/granted.md) — Indicates the user grants the app permission to record audio.
- [`AVAudioApplication.recordPermission.denied`](recordpermission-swift.enum/denied.md) — Indicates the user denies the app permission to record audio.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requesting audio recording permission

- [`requestRecordPermission(completionHandler:)`](requestrecordpermission(completionhandler_)~489c69.md) — Determines whether the app has permission to record audio.
- [`recordPermission`](recordpermission-swift.property.md) — The app’s permission to record audio.
