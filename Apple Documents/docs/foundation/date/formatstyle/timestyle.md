---
title: "Date.FormatStyle.TimeStyle"
path: /documentation/foundation/date/formatstyle/timestyle
url: https://developer.apple.com/documentation/foundation/date/formatstyle/timestyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.FormatStyle.TimeStyle

*Structure*

Type that defines time styles varied in length or components included.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct TimeStyle
```

## Overview

The exact format depends on the locale. Possible time styles include [`omitted`](timestyle/omitted.md), [`shortened`](timestyle/shortened.md), [`standard`](timestyle/standard.md), and [`complete`](timestyle/complete.md).

The following code sample shows a variety of time style format results using the `en_US` locale.

```swift
let meetingDate = Date()
meetingDate.formatted(date: .numeric, time: .omitted)
// 10/17/2020
 
meetingDate.formatted(date: .numeric, time: .shortened)
// 10/17/2020, 9:54 PM
 
meetingDate.formatted(date: .numeric, time: .standard)
// 10/17/2020, 9:54:29 PM
 
meetingDate.formatted(date: .numeric, time: .complete)
// 10/17/2020, 9:54:29 PM CDT

meetingDate.formatted()
// 10/17/2020, 9:54 PM

```

The default time style is [`shortened`](timestyle/shortened.md).

## Topics

### Modifying a Time Style

- [`complete`](timestyle/complete.md) — A time style with all components represented.
- [`omitted`](timestyle/omitted.md) — A time style with no time-related components represented.
- [`shortened`](timestyle/shortened.md) — A shortened time style with only the hour, minute, and day period components represented.
- [`standard`](timestyle/standard.md) — A time style with all components except the time zone represented.

### Comparing Time Styles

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

### Specifying the Time Format

- [`hour(_:)`](hour(__)~29ee5f.md) — Modifies the date format style to use the specified hour format style.
- [`minute(_:)`](minute(__)~8c3127.md) — Modifies the date format style to use the specified minute format style.
- [`second(_:)`](second(__)~079b20.md) — Modifies the date format style to use the specified second format style.
- [`secondFraction(_:)`](secondfraction(__)~83e420.md) — Modifies the date format style to use the specified second fraction format style.
- [`timeZone(_:)`](timezone(__)~709003.md) — Modifies the date format style to use the specified time zone format style.
