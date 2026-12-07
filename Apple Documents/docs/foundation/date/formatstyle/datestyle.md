---
title: "Date.FormatStyle.DateStyle"
path: /documentation/foundation/date/formatstyle/datestyle
url: https://developer.apple.com/documentation/foundation/date/formatstyle/datestyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.FormatStyle.DateStyle

*Structure*

Type that defines date styles varied in length or components included.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct DateStyle
```

## Overview

The exact format depends on the locale. Possible values of date style include [`omitted`](datestyle/omitted.md), [`numeric`](datestyle/numeric.md), [`abbreviated`](datestyle/abbreviated.md), [`long`](datestyle/long.md), and [`complete`](datestyle/complete.md).

The following code sample shows a variety of date style format results using the `en_US` locale.

```swift
let meetingDate = Date()
meetingDate.formatted(date: .omitted, time: .standard) 
// 9:42:14 AM

meetingDate.formatted(date: .numeric, time: .omitted) 
// 10/17/2020

meetingDate.formatted(date: .abbreviated, time: .omitted)
// Oct 17, 2020

meetingDate.formatted(date: .long, time: .omitted) 
// October 17, 2020

meetingDate.formatted(date: .complete, time: .omitted) 
// Saturday, October 17, 2020

meetingDate.formatted()
// 10/17/2020, 9:42 AM
```

The default date style is `numeric`.

## Topics

### Modifying a Date Style

- [`abbreviated`](datestyle/abbreviated.md) — A date style with some components abbreviated for space-constrained applications.
- [`complete`](datestyle/complete.md) — A date style with all components represented.
- [`long`](datestyle/long.md) — A lengthened date style with the full month, day of month, and year components represented.
- [`numeric`](datestyle/numeric.md) — A date style with the month, day of month, and year components represented as numeric values.
- [`omitted`](datestyle/omitted.md) — A date style with no date-related components represented.

### Comparing Date Styles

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

### Specifying the Date Format

- [`day(_:)`](day(__)~696d9b.md) — Modifies the date format style to use the specified day format style.
- [`dayOfYear(_:)`](dayofyear(__)~16d53b.md) — Modifies the date format style to use the specified day of the year format style.
- [`era(_:)`](era(__)~b189f1.md) — Modifies the date format style to use the specified era format style.
- [`month(_:)`](month(__)~fd0916.md) — Modifies the date format style to use the specified month format style.
- [`quarter(_:)`](quarter(__)~335f9b.md) — Modifies the date format style to use the specified quarter format style.
- [`week(_:)`](week(__)~194973.md) — Modifies the date format style to use the specified week format style.
- [`weekday(_:)`](weekday(__)~eb766e.md) — Modifies the date format style to use the specified weekday format style.
- [`year(_:)`](year(__)~1fdd11.md) — Modifies the date format style to use the specified year format style.
