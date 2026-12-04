---
title: "CFURLError"
path: /documentation/corefoundation/cfurlerror
url: https://developer.apple.com/documentation/corefoundation/cfurlerror
kind: enum
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFURLError

*Enumeration*

`CFURL` error codes.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
enum CFURLError
```

## Topics

### Constants

- [`CFURLError.unknownError`](cfurlerror/unknownerror.md) — Indicates an unknown error. *(deprecated)*
- [`CFURLError.unknownSchemeError`](cfurlerror/unknownschemeerror.md) — Indicates that the scheme is not recognized. *(deprecated)*
- [`CFURLError.resourceNotFoundError`](cfurlerror/resourcenotfounderror.md) — Indicates a resource was not found. *(deprecated)*
- [`CFURLError.resourceAccessViolationError`](cfurlerror/resourceaccessviolationerror.md) — Indicates an error in accessing a resource. *(deprecated)*
- [`CFURLError.remoteHostUnavailableError`](cfurlerror/remotehostunavailableerror.md) — Indicates a remote host is unavailable. *(deprecated)*
- [`CFURLError.improperArgumentsError`](cfurlerror/improperargumentserror.md) — Indicates one or more arguments are improper. *(deprecated)*
- [`CFURLError.unknownPropertyKeyError`](cfurlerror/unknownpropertykeyerror.md) — Indicates a property key is unknown. *(deprecated)*
- [`CFURLError.propertyKeyUnavailableError`](cfurlerror/propertykeyunavailableerror.md) — Indicates a property key was unavailable. *(deprecated)*
- [`CFURLError.timeoutError`](cfurlerror/timeouterror.md) — Indicates a timeout. *(deprecated)*

### Initializers

- [`init(rawValue:)`](cfurlerror/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [File URL Properties](file-url-properties.md) — Properties for file URL resources.
- [HTTP URL Properties](http-url-properties.md) — Properties for HTTP URL resources.
