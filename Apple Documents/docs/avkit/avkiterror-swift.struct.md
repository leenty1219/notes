---
title: "AVKitError"
path: /documentation/avkit/avkiterror-swift.struct
url: https://developer.apple.com/documentation/avkit/avkiterror-swift.struct
kind: struct
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# AVKitError

*Structure*

A structure that represents a framework error.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
struct AVKitError
```

## Topics

### Inspecting an error

- [`errorDomain`](avkiterror-swift.struct/errordomain.md)
- [`AVKitError.Code`](avkiterror-swift.struct/code.md) — Constants that identify framework error codes.
- [Error constants](error-constants.md) — Error code constants for framework operations.

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`AVKitErrorDomain`](avkiterrordomain.md) — The domain of errors the framework generates.
- [`AVKitError.Code`](avkiterror-swift.struct/code.md) — Constants that identify framework error codes.
- [Error constants](error-constants.md) — Error code constants for framework operations.
