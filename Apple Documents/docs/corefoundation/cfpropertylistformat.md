---
title: "CFPropertyListFormat"
path: /documentation/corefoundation/cfpropertylistformat
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistformat
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPropertyListFormat

*Enumeration*

Specifies the format of a property list.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFPropertyListFormat
```

## Topics

### Constants

- [`CFPropertyListFormat.openStepFormat`](cfpropertylistformat/openstepformat.md) — OpenStep format (use of this format is discouraged).
- [`CFPropertyListFormat.xmlFormat_v1_0`](cfpropertylistformat/xmlformat_v1_0.md) — XML format version 1.0.
- [`CFPropertyListFormat.binaryFormat_v1_0`](cfpropertylistformat/binaryformat_v1_0.md) — Binary format version 1.0.

### Initializers

- [`init(rawValue:)`](cfpropertylistformat/init(rawvalue_)~856649.md)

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

- [Property List Mutability Options](property_list_mutability_options.md) — Option flags that determine the degree of mutability of newly created property lists.
- [Reading and Writing Error Codes](1429999-reading-and-writing-error-codes.md) — Error codes for property list reading and writing functions such as [`CFPropertyListCreateWithData(_:_:_:_:_:)`](cfpropertylistcreatewithdata(__________)~5850e0.md).
