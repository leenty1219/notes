---
title: "Date.FormatStyle.Symbol.Hour.AMPMStyle"
path: /documentation/foundation/date/formatstyle/symbol/hour/ampmstyle
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/hour/ampmstyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.FormatStyle.Symbol.Hour.AMPMStyle

*Structure*

The format style of the string representation of the day period, before or after noon, in a date.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AMPMStyle
```

## Overview

Possible values for this style are: [`omitted`](ampmstyle/omitted.md), [`narrow`](ampmstyle/narrow.md), [`abbreviated`](ampmstyle/abbreviated.md), and [`wide`](ampmstyle/wide.md).

## Topics

### Creating AMPM Styles

- [`abbreviated`](ampmstyle/abbreviated.md) — A type that specifies the abbreviated day period for when the locale prefers using day period with hour.
- [`narrow`](ampmstyle/narrow.md) — A type that specifies the narrow day period if the locale prefers using day period with hour.
- [`omitted`](ampmstyle/omitted.md) — A type that hides the day period marker.
- [`wide`](ampmstyle/wide.md) — A type that represents the wide day period if the locale prefers using day period with hour.

### Comparing AMPM Styles

- [`==(_:_:)`](../../../==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.

## Relationships

### Conforms To

- [`Decodable`](../../../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
