---
title: "Date.FormatStyle.Symbol.DayPeriod.Width"
path: /documentation/foundation/date/formatstyle/symbol/dayperiod/width
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/dayperiod/width
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.FormatStyle.Symbol.DayPeriod.Width

*Enumeration*

A type representing the width of a day period in a format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum Width
```

## Overview

The possible values of a width are `abbreviated`, `narrow`, and `wide`.

## Topics

### Modifying a Day Period Width

- [`Date.FormatStyle.Symbol.DayPeriod.Width.abbreviated`](width/abbreviated.md) — A shortened day period width representation.
- [`Date.FormatStyle.Symbol.DayPeriod.Width.narrow`](width/narrow.md) — The shortest day period width representation.
- [`Date.FormatStyle.Symbol.DayPeriod.Width.wide`](width/wide.md) — A full day period width representation.

### Comparing Day Period Widths

- [`==(_:_:)`](../../../==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.

## Relationships

### Conforms To

- [`Equatable`](../../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
