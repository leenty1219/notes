---
title: "CGPDFObjectType"
path: /documentation/coregraphics/cgpdfobjecttype
url: https://developer.apple.com/documentation/coregraphics/cgpdfobjecttype
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPDFObjectType

*Enumeration*

Types of PDF object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGPDFObjectType
```

## Topics

### Constants

- [`CGPDFObjectType.null`](cgpdfobjecttype/null.md) — The type for a PDF null.
- [`CGPDFObjectType.boolean`](cgpdfobjecttype/boolean.md) — The type for a PDF Boolean.
- [`CGPDFObjectType.integer`](cgpdfobjecttype/integer.md) — The type for a PDF integer.
- [`CGPDFObjectType.real`](cgpdfobjecttype/real.md) — The type for a PDF real.
- [`CGPDFObjectType.name`](cgpdfobjecttype/name.md) — Type for a PDF name.
- [`CGPDFObjectType.string`](cgpdfobjecttype/string.md) — The type for a PDF string.
- [`CGPDFObjectType.array`](cgpdfobjecttype/array.md) — Type for a PDF array.
- [`CGPDFObjectType.dictionary`](cgpdfobjecttype/dictionary.md) — The type for a PDF dictionary.
- [`CGPDFObjectType.stream`](cgpdfobjecttype/stream.md) — The type for a PDF stream.

### Initializers

- [`init(rawValue:)`](cgpdfobjecttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
