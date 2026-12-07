---
title: "CMTag.Value"
path: /documentation/coremedia/cmtag-swift.class/value
url: https://developer.apple.com/documentation/coremedia/cmtag-swift.class/value
kind: enum
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTag.Value

*Enumeration*

A wrapper type for a value associated with a tag.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum Value
```

## Topics

### Value Types

- [`CMTag.Value.int64(_:)`](value/int64(__)~386d46.md) — Represents a 64-bit integer.
- [`CMTag.Value.float64(_:)`](value/float64(__)~374df9.md) — Represents a 64-bit floating point number.
- [`CMTag.Value.flags(_:)`](value/flags(__)~7ede81.md) — Represents a 64-bit wide bitflag field.
- [`CMTag.Value.osType(_:)`](value/ostype(__)~5af637.md) — Represents a 64-bit identifier used by the operating system.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
