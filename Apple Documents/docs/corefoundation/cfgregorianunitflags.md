---
title: "CFGregorianUnitFlags"
path: /documentation/corefoundation/cfgregorianunitflags
url: https://developer.apple.com/documentation/corefoundation/cfgregorianunitflags
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFGregorianUnitFlags

*Structure*

These option flags are used as a mask to indicate a specific set of fields in the CFGregorianDate or CFGregorianUnits structures.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFGregorianUnitFlags
```

## Overview

These flags are used with functions such as [`CFGregorianDateIsValid(_:_:)`](cfgregoriandateisvalid(____)~af6eea.md) and [`CFAbsoluteTimeGetDifferenceAsGregorianUnits(_:_:_:_:)`](cfabsolutetimegetdifferenceasgregorianunits(________)~a131dc.md) which operate on a CFGregorianDate or CFGregorianUnits structure. For more details, see the discussion of those functions.

## Topics

### Constants

- [`unitsYears`](cfgregorianunitflags/unitsyears.md) — Specifies the year field. *(deprecated)*
- [`unitsMonths`](cfgregorianunitflags/unitsmonths.md) — Specifies the month field. *(deprecated)*
- [`unitsDays`](cfgregorianunitflags/unitsdays.md) — Specifies the day field. *(deprecated)*
- [`unitsHours`](cfgregorianunitflags/unitshours.md) — Specifies the hours field. *(deprecated)*
- [`unitsMinutes`](cfgregorianunitflags/unitsminutes.md) — Specifies the minutes field. *(deprecated)*
- [`unitsSeconds`](cfgregorianunitflags/unitsseconds.md) — Specifies the seconds field. *(deprecated)*
- [`allUnits`](cfgregorianunitflags/allunits.md) — Specifies all fields. *(deprecated)*

### Initializers

- [`init(rawValue:)`](cfgregorianunitflags/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [Predefined Time Interval Values](predefined-time-interval-values.md) — Time intervals between the absolute reference date and certain other dates.
