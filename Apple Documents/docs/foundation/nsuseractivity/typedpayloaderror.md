---
title: "NSUserActivity.TypedPayloadError"
path: /documentation/foundation/nsuseractivity/typedpayloaderror
url: https://developer.apple.com/documentation/foundation/nsuseractivity/typedpayloaderror
kind: enum
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSUserActivity.TypedPayloadError

*Enumeration*

An enumeration that describes the error types for getting and setting a typed payload.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum TypedPayloadError
```

## Overview

Use this enumeration to manage errors from [`typedPayload(_:)`](typedpayload(__)~a3e3d1.md) and [`setTypedPayload(_:)`](settypedpayload(__)~e7d9f3.md).

## Topics

### Typed payload errors

- [`NSUserActivity.TypedPayloadError.encodingError`](typedpayloaderror/encodingerror.md) — An encoding error that indicates that the content failed to encode into a valid dictionary.
- [`NSUserActivity.TypedPayloadError.invalidContent`](typedpayloaderror/invalidcontent.md) — A decoding error that indicates that the user info dictionary is empty or invalid.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing type-safe access to user info

- [`setTypedPayload(_:)`](settypedpayload(__)~e7d9f3.md) — Encodes the specified payload into the user activity’s user info dictionary.
- [`typedPayload(_:)`](typedpayload(__)~a3e3d1.md) — Decodes the user activity’s user info dictionary as an instance of the specified type.
