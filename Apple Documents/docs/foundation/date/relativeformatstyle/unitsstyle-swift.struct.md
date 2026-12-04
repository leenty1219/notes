---
title: "Date.RelativeFormatStyle.UnitsStyle"
path: /documentation/foundation/date/relativeformatstyle/unitsstyle-swift.struct
url: https://developer.apple.com/documentation/foundation/date/relativeformatstyle/unitsstyle-swift.struct
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.RelativeFormatStyle.UnitsStyle

*Structure*

A type that represents the style to use when formatting the units of relative dates.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct UnitsStyle
```

## Overview

Cases include [`wide`](unitsstyle-swift.struct/wide.md), [`narrow`](unitsstyle-swift.struct/narrow.md), [`abbreviated`](unitsstyle-swift.struct/abbreviated.md) and [`spellOut`](unitsstyle-swift.struct/spellout.md).

## Topics

### Modifying a Relative Date Format Units Style

- [`abbreviated`](unitsstyle-swift.struct/abbreviated.md) — A style that uses abbreviated units, such as “2 mo. ago”.
- [`narrow`](unitsstyle-swift.struct/narrow.md) — A style that uses the shortest units, such as “2 mo. ago”.
- [`spellOut`](unitsstyle-swift.struct/spellout.md) — A style that spells out units, such as “two months ago”.
- [`wide`](unitsstyle-swift.struct/wide.md) — A style that uses full representation of units, such as “2 months ago”.

### Comparing Relative Date Format Units Styles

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

- [`Date.RelativeFormatStyle.Presentation`](presentation-swift.struct.md) — A type that represents the style to use when formatting relative dates, such as “1 week ago” or “last week”.
