---
title: "Date.ComponentsFormatStyle.Style"
path: /documentation/foundation/date/componentsformatstyle/style-swift.struct
url: https://developer.apple.com/documentation/foundation/date/componentsformatstyle/style-swift.struct
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.ComponentsFormatStyle.Style

*Structure*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Style
```

## Topics

### Type Properties

- [`abbreviated`](style-swift.struct/abbreviated.md) — Shows the fields in the abbreviation. For example, “2 hr, 10 min”, “2小時10分鐘”
- [`condensedAbbreviated`](style-swift.struct/condensedabbreviated.md) — Uses the abbreviated form but condensed if possible. For example, “2hr 10min”, “2小時10分鐘”
- [`narrow`](style-swift.struct/narrow.md) — Shows the fields in the shortest form possible. For example, “2h 10m”, “2時10分”
- [`spellOut`](style-swift.struct/spellout.md) — Values are spelled out and fields are displayed in their full name. For example, “two hours, ten minutes”, “2小時10分鐘”
- [`wide`](style-swift.struct/wide.md) — Shows the fields in their full spelling. For example, “2 hour, 10 minutes”, “2小時10分鐘”

## Relationships

### Conforms To

- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
