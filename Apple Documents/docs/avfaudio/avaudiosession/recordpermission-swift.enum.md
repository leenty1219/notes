---
title: "AVAudioSession.RecordPermission"
path: /documentation/avfaudio/avaudiosession/recordpermission-swift.enum
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/recordpermission-swift.enum
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.RecordPermission

*Enumeration*

The values that define the current state of the record permission request.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum RecordPermission
```

## Overview

The [`recordPermission`](recordpermission-swift.property.md) property returns these values.

## Topics

### Creating a record permission

- [`init(rawValue:)`](recordpermission-swift.enum/init(rawvalue_)~856649.md)

### Checking record permissions

- [`AVAudioSession.RecordPermission.undetermined`](recordpermission-swift.enum/undetermined.md) — A value that indicates that the user hasn’t granted or denied recording permission. *(deprecated)*
- [`AVAudioSession.RecordPermission.denied`](recordpermission-swift.enum/denied.md) — A value that indicates that the user has denied recording permission. *(deprecated)*
- [`AVAudioSession.RecordPermission.granted`](recordpermission-swift.enum/granted.md) — A value that indicates that the user has granted recording permission. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
