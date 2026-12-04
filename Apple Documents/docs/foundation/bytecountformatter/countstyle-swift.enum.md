---
title: "ByteCountFormatter.CountStyle"
path: /documentation/foundation/bytecountformatter/countstyle-swift.enum
url: https://developer.apple.com/documentation/foundation/bytecountformatter/countstyle-swift.enum
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ByteCountFormatter.CountStyle

*Enumeration*

Specifies display of file or storage byte counts. The display style is platform specific.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CountStyle
```

## Topics

### Constants

- [`ByteCountFormatter.CountStyle.file`](countstyle-swift.enum/file.md) — Specifies display of file byte counts. The actual behavior for this is platform-specific; in macOS 10.8, this uses the decimal style, but that may change over time.
- [`ByteCountFormatter.CountStyle.memory`](countstyle-swift.enum/memory.md) — Specifies display of memory byte counts. The actual behavior for this is platform-specific; in macOS 10.8, this uses the binary style, but that may change over time.
- [`ByteCountFormatter.CountStyle.decimal`](countstyle-swift.enum/decimal.md) — Causes 1000 bytes to be shown as 1 KB. It is better to use [`ByteCountFormatter.CountStyle.file`](countstyle-swift.enum/file.md) or [`ByteCountFormatter.CountStyle.memory`](countstyle-swift.enum/memory.md) in most cases.
- [`ByteCountFormatter.CountStyle.binary`](countstyle-swift.enum/binary.md) — Causes 1024 bytes to be shown as 1 KB. It is better to use [`ByteCountFormatter.CountStyle.file`](countstyle-swift.enum/file.md) or [`ByteCountFormatter.CountStyle.memory`](countstyle-swift.enum/memory.md) in most cases.

### Initializers

- [`init(rawValue:)`](countstyle-swift.enum/init(rawvalue_)~856649.md)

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

- [`ByteCountFormatter.Units`](units.md) — Specifies the units appropriate for the formatter to display. Specifying any units explicitly causes just those units to be used in showing the number.
