---
title: "LocalizedError"
path: /documentation/foundation/localizederror
url: https://developer.apple.com/documentation/foundation/localizederror
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# LocalizedError

*Protocol*

A specialized error that provides localized messages describing the error and why it occurred.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol LocalizedError : Error
```

## Topics

### Instance Properties

- [`errorDescription`](localizederror/errordescription.md) — A localized message describing what error occurred.
- [`failureReason`](localizederror/failurereason.md) — A localized message describing the reason for the failure.
- [`helpAnchor`](localizederror/helpanchor.md) — A localized message providing “help” text if the user requests help.
- [`recoverySuggestion`](localizederror/recoverysuggestion.md) — A localized message describing how one might recover from the failure.

## Relationships

### Inherits From

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User-Relevant Errors

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`NSError`](nserror.md) — Information about an error condition including a domain, a domain-specific error code, and application-specific information.
- [`RecoverableError`](recoverableerror.md) — A specialized error that may be recoverable by presenting several potential recovery options to the user.
- [`CustomNSError`](customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
