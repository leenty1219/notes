---
title: "NFCPresentmentIntentAssertion.Error"
path: /documentation/corenfc/nfcpresentmentintentassertion/error
url: https://developer.apple.com/documentation/corenfc/nfcpresentmentintentassertion/error
kind: enum
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# NFCPresentmentIntentAssertion.Error

*Enumeration*

An error type that indicates problems with the presentment intent assertion.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
enum Error
```

## Topics

### Presentment intent assertion errors

- [`NFCPresentmentIntentAssertion.Error.systemEligibilityFailed`](error/systemeligibilityfailed.md) — The current system isn’t eligible to use this service.
- [`NFCPresentmentIntentAssertion.Error.systemNotAvailable`](error/systemnotavailable.md) — The system is unavailable because it’s in the cool-down period.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Testing presentment intention validity

- [`isValid`](isvalid.md) — A Boolean property that indicates whether the presentment intent assertion instance is still valid.
