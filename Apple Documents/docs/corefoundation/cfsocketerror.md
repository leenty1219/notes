---
title: "CFSocketError"
path: /documentation/corefoundation/cfsocketerror
url: https://developer.apple.com/documentation/corefoundation/cfsocketerror
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketError

*Enumeration*

Error codes for many CFSocket functions.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFSocketError
```

## Topics

### Constants

- [`CFSocketError.success`](cfsocketerror/success.md) — The socket operation succeeded.
- [`CFSocketError.error`](cfsocketerror/error.md) — The socket operation failed.
- [`CFSocketError.timeout`](cfsocketerror/timeout.md) — The socket operation timed out.

### Initializers

- [`init(rawValue:)`](cfsocketerror/init(rawvalue_)~856649.md)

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

- [`CFSocketCallBackType`](cfsocketcallbacktype.md) — Types of socket activity that can cause the callback function of a CFSocket object to be called.
- [CFSocket Flags](1560944-cfsocket-flags.md) — Flags that can be set on a CFSocket object to control its behavior.
