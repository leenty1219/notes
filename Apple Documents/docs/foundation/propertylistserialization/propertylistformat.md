---
title: "PropertyListSerialization.PropertyListFormat"
path: /documentation/foundation/propertylistserialization/propertylistformat
url: https://developer.apple.com/documentation/foundation/propertylistserialization/propertylistformat
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PropertyListSerialization.PropertyListFormat

*Enumeration*

These constants are used to specify a property list serialization format.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum PropertyListFormat
```

## Topics

### Constants

- [`PropertyListSerialization.PropertyListFormat.openStep`](propertylistformat/openstep.md) — Specifies the ASCII property list format inherited from the OpenStep APIs.
- [`PropertyListSerialization.PropertyListFormat.xml`](propertylistformat/xml.md) — Specifies the XML property list format.
- [`PropertyListSerialization.PropertyListFormat.binary`](propertylistformat/binary.md) — Specifies the binary property list format.

### Initializers

- [`init(rawValue:)`](propertylistformat/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`PropertyListSerialization.MutabilityOptions`](mutabilityoptions.md) — These constants specify mutability options in property lists.
- [`PropertyListSerialization.ReadOptions`](readoptions.md) — The only read options supported are described in [`PropertyListSerialization.MutabilityOptions`](mutabilityoptions.md).
