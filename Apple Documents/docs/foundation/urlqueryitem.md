---
title: "URLQueryItem"
path: /documentation/foundation/urlqueryitem
url: https://developer.apple.com/documentation/foundation/urlqueryitem
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLQueryItem

*Structure*

A single name-value pair from the query portion of a URL.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct URLQueryItem
```

## Topics

### Creating Query Items

- [`init(name:value:)`](urlqueryitem/init(name_value_)~cf420b.md) — Creates a new query item with the name and value you specify.

### Accessing the Item’s Components

- [`name`](urlqueryitem/name.md) — The name of the query item.
- [`value`](urlqueryitem/value.md) — The value for the query item.

### Using Reference Types

- [`NSURLQueryItem`](nsurlqueryitem.md) — An object representing a single name/value pair for an item in the query portion of a URL.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### URLs

- [`URL`](url.md) — A value that identifies the location of a resource, such as an item on a remote server or the path to a local file.
- [`URLComponents`](urlcomponents.md) — A structure that parses URLs into and constructs URLs from their constituent parts.
