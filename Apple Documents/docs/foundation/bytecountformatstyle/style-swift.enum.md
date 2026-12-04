---
title: "ByteCountFormatStyle.Style"
path: /documentation/foundation/bytecountformatstyle/style-swift.enum
url: https://developer.apple.com/documentation/foundation/bytecountformatstyle/style-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ByteCountFormatStyle.Style

*Enumeration*

The semantic style to use when formatting a byte count value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum Style
```

## Topics

### Byte count styles

- [`ByteCountFormatStyle.Style.binary`](style-swift.enum/binary.md) — A style for representing byte counts as binary values.
- [`ByteCountFormatStyle.Style.decimal`](style-swift.enum/decimal.md) — A style for representing byte counts as decimal values.
- [`ByteCountFormatStyle.Style.file`](style-swift.enum/file.md) — A style for representing file system storage.
- [`ByteCountFormatStyle.Style.memory`](style-swift.enum/memory.md) — The style for representing memory usage.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Customizing style behavior

- [`style`](style-swift.property.md) — The semantic style the format style uses to represent a byte count value.
