---
title: "CustomNSError"
path: /documentation/foundation/customnserror
url: https://developer.apple.com/documentation/foundation/customnserror
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CustomNSError

*Protocol*

A specialized error that provides a domain, error code, and user-info dictionary.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol CustomNSError : Error
```

## Topics

### Instance Properties

- [`errorCode`](customnserror/errorcode.md) — The error code within the given domain.
- [`errorUserInfo`](customnserror/erroruserinfo.md) — The user-info dictionary.

### Type Properties

- [`errorDomain`](customnserror/errordomain.md) — The domain of the error.

## Relationships

### Inherits From

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`CocoaError`](cocoaerror.md) — Describes errors within the Cocoa error domain.
- [`MachError`](macherror.md) — Describes an error in the Mach error domain.
- [`POSIXError`](posixerror.md) — Describes an error in the POSIX error domain.
- [`URLError`](urlerror.md) — Error codes returned by URL loading APIs.

## See Also

### User-Relevant Errors

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`NSError`](nserror.md) — Information about an error condition including a domain, a domain-specific error code, and application-specific information.
- [`LocalizedError`](localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`RecoverableError`](recoverableerror.md) — A specialized error that may be recoverable by presenting several potential recovery options to the user.
