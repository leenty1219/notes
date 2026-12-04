---
title: "FileManager.URLRelationship"
path: /documentation/foundation/filemanager/urlrelationship
url: https://developer.apple.com/documentation/foundation/filemanager/urlrelationship
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.URLRelationship

*Enumeration*

Constants indicating the relationship between a directory and an item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum URLRelationship
```

## Topics

### URL Relationships

- [`FileManager.URLRelationship.contains`](urlrelationship/contains.md) — The directory contains the specified item.
- [`FileManager.URLRelationship.same`](urlrelationship/same.md) — The directory and the item are the same. This relationship occurs when the value of the [`fileResourceIdentifierKey`](../urlresourcekey/fileresourceidentifierkey.md) is the same for the directory and item.
- [`FileManager.URLRelationship.other`](urlrelationship/other.md) — The directory does not contain the item and is not the same as the item.

### Initializers

- [`init(rawValue:)`](urlrelationship/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the relationship between items

- [`getRelationship(_:ofDirectoryAt:toItemAt:)`](getrelationship(__ofdirectoryat_toitemat_)~3e96e2.md) — Determines the type of relationship that exists between a directory and an item.
- [`getRelationship(_:of:in:toItemAt:)`](getrelationship(__of_in_toitemat_)~b513b7.md) — Determines the type of relationship that exists between a system directory and the specified item.
