---
title: "AudioHardwareError"
path: /documentation/coreaudio/audiohardwareerror
url: https://developer.apple.com/documentation/coreaudio/audiohardwareerror
kind: struct
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwareError

*Structure*

Represents errors returned by the HAL

**Availability:** Mac Catalyst, macOS 15.0+

```swift
struct AudioHardwareError
```

## Topics

### Initializers

- [`init(_:)`](audiohardwareerror/init(__)~00a2b9.md)

### Instance Properties

- [`error`](audiohardwareerror/error.md)
- [`errorDescription`](audiohardwareerror/errordescription.md) — Provides localized descriptions for the error constants unique to HAL . Note that the HAL’s functions can and will return other codes that are not covered here, in which case no description is provided.

## Relationships

### Conforms To

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`LocalizedError`](../foundation/localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
