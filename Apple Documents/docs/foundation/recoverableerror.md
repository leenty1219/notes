---
title: "RecoverableError"
path: /documentation/foundation/recoverableerror
url: https://developer.apple.com/documentation/foundation/recoverableerror
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# RecoverableError

*Protocol*

A specialized error that may be recoverable by presenting several potential recovery options to the user.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol RecoverableError : Error
```

## Topics

### Instance Properties

- [`recoveryOptions`](recoverableerror/recoveryoptions.md) — Provides a set of possible recovery options to present to the user.

### Instance Methods

- [`attemptRecovery(optionIndex:)`](recoverableerror/attemptrecovery(optionindex_)~51b304.md) — Attempt to recover from this error when the user selected the option at the given index. Returns true to indicate successful recovery, and false otherwise.
- [`attemptRecovery(optionIndex:resultHandler:)`](recoverableerror/attemptrecovery(optionindex_resulthandler_)~c960b8.md) — Attempt to recover from this error when the user selected the option at the given index. This routine must call handler and indicate whether recovery was successful (or not).

## Relationships

### Inherits From

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User-Relevant Errors

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`NSError`](nserror.md) — Information about an error condition including a domain, a domain-specific error code, and application-specific information.
- [`LocalizedError`](localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`CustomNSError`](customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
