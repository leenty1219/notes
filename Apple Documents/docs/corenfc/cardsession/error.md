---
title: "CardSession.Error"
path: /documentation/corenfc/cardsession/error
url: https://developer.apple.com/documentation/corenfc/cardsession/error
kind: enum
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.Error

*Enumeration*

An error type that indicates problems with a card session.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
enum Error
```

## Topics

### Card session errors

- [`CardSession.Error.invalidated`](error/invalidated.md) — The system invalidated the card session.
- [`CardSession.Error.userInvalidated`](error/userinvalidated.md) — The person using the app invalidated the card session.
- [`CardSession.Error.maxSessionDurationReached`](error/maxsessiondurationreached.md) — The session is no longer valid because it reached its maximum duration.
- [`CardSession.Error.transmissionError`](error/transmissionerror.md) — The card session experienced a general error transmitting data.
- [`CardSession.Error.systemNotAvailable`](error/systemnotavailable.md) — A system resource is currently unavailable.
- [`CardSession.Error.accessNotAccepted`](error/accessnotaccepted.md) — The person using the app hasn’t yet accepted or declined your app’s request to use the NFC card emulation service.
- [`CardSession.Error.systemEligibilityFailed`](error/systemeligibilityfailed.md) — The current system setting or hardware configuation isn’t eligible to use the NFC card emulation service.
- [`CardSession.Error.emulationStopped`](error/emulationstopped.md) — The card emulation stopped.
- [`CardSession.Error.radioDisabled`](error/radiodisabled.md) — The card session failed because the NFC radio is disabled.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a card session

- [`init()`](init().md) — Creates a contactless card session.
