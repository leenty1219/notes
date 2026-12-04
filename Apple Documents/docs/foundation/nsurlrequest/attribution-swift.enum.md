---
title: "NSURLRequest.Attribution"
path: /documentation/foundation/nsurlrequest/attribution-swift.enum
url: https://developer.apple.com/documentation/foundation/nsurlrequest/attribution-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NSURLRequest.Attribution

*Enumeration*

The entities that can make a network request.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum Attribution
```

## Overview

Use one of these values when setting the [`attribution`](../urlrequest/attribution-swift.property.md) parameter of a [`URLRequest`](../urlrequest.md). If you don’t set a value, the system assumes [`NSURLRequest.Attribution.developer`](attribution-swift.enum/developer.md).

## Topics

### Request sources

- [`NSURLRequest.Attribution.developer`](attribution-swift.enum/developer.md) — A developer-initiated network request.
- [`NSURLRequest.Attribution.user`](attribution-swift.enum/user.md) — The user explicitly directs the app to make a network request.

### Initializers

- [`init(rawValue:)`](attribution-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Indicating the source of the request

- [`attribution`](../nsmutableurlrequest/attribution.md) — The entity that initiates the network request.
