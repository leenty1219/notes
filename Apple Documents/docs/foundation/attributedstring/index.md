---
title: "AttributedString.Index"
path: /documentation/foundation/attributedstring/index
url: https://developer.apple.com/documentation/foundation/attributedstring/index
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.Index

*Structure*

A type that represents the position of a character or code unit within an attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Index
```

## Topics

### Initializers

- [`init(_:within:)`](index/init(__within_)~bff1e8.md)

### Instance Methods

- [`isValid(within:)`](index/isvalid(within_)-6wjr6~c1faef.md) — Indicates whether the index is valid for use with the provided discontiguous attributed string.
- [`isValid(within:)`](index/isvalid(within_)-8fw50~33bcf0.md) — Indicates whether the index is valid for use with the provided attributed string.

## Relationships

### Conforms To

- [`Comparable`](../../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Modifying an Attributed String

- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts the specified string at a specific index in the attributed string.
- [`removeSubrange(_:)`](removesubrange(__)~2102cc.md) — Removes a range of characters from the attributed string.
- [`replaceSubrange(_:with:)`](replacesubrange(__with_)~d12b56.md) — Replaces the contents in a range of the attributed string.
