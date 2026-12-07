---
title: "CMClock.Error"
path: /documentation/coremedia/cmclock/error
url: https://developer.apple.com/documentation/coremedia/cmclock/error
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClock.Error

*Structure*

Constants that describe clock errors.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Error
```

## Topics

### Constants

- [`allocationFailed`](error/allocationfailed.md) — An error that indicates the allocation fails.
- [`invalidParameter`](error/invalidparameter.md) — An error that indicates an invalid parameter.
- [`missingRequiredParameter`](error/missingrequiredparameter.md) — An error that indicates a missing parameter the function requires.
- [`unsupportedOperation`](error/unsupportedoperation.md) — An error that indicates an operation the system doesn’t support.

### Type Properties

- [`preferredStartTimeNotAvailable`](error/preferredstarttimenotavailable.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
