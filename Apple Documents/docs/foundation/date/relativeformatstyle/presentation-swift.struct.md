---
title: "Date.RelativeFormatStyle.Presentation"
path: /documentation/foundation/date/relativeformatstyle/presentation-swift.struct
url: https://developer.apple.com/documentation/foundation/date/relativeformatstyle/presentation-swift.struct
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.RelativeFormatStyle.Presentation

*Structure*

A type that represents the style to use when formatting relative dates, such as “1 week ago” or “last week”.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Presentation
```

## Overview

Cases include `named` and `numeric`.

## Topics

### Modifying Relative Date Style Presentations

- [`named`](presentation-swift.struct/named.md) — A style that uses named styles to describe relative dates, such as “yesterday”, “last week”, or “next week”.
- [`numeric`](presentation-swift.struct/numeric.md) — A style that uses a numeric style to describe relative dates, such as “1 day ago” or “in 3 weeks”.

### Comparing Relative Date Style Presentations

- [`==(_:_:)`](../==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.

## Relationships

### Conforms To

- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Types

- [`Date.RelativeFormatStyle.UnitsStyle`](unitsstyle-swift.struct.md) — A type that represents the style to use when formatting the units of relative dates.
