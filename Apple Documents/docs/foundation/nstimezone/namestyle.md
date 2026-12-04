---
title: "NSTimeZone.NameStyle"
path: /documentation/foundation/nstimezone/namestyle
url: https://developer.apple.com/documentation/foundation/nstimezone/namestyle
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSTimeZone.NameStyle

*Enumeration*

Constants you use to specify a style when presenting time zone names.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum NameStyle
```

## Topics

### Constants

- [`NSTimeZone.NameStyle.standard`](namestyle/standard.md) — Specifies a standard name style. For example, “Central Standard Time” for Central Time.
- [`NSTimeZone.NameStyle.shortStandard`](namestyle/shortstandard.md) — Specifies a short name style. For example, “CST” for Central Time.
- [`NSTimeZone.NameStyle.daylightSaving`](namestyle/daylightsaving.md) — Specifies a daylight saving name style. For example, “Central Daylight Time” for Central Time.
- [`NSTimeZone.NameStyle.shortDaylightSaving`](namestyle/shortdaylightsaving.md) — Specifies a short daylight saving name style.  For example, “CDT” for Central Time.
- [`NSTimeZone.NameStyle.generic`](namestyle/generic.md) — Specifies a generic name style. For example, “Central Time” for Central Time.
- [`NSTimeZone.NameStyle.shortGeneric`](namestyle/shortgeneric.md) — Specifies a generic time zone name. For example, “CT” for Central Time.

### Initializers

- [`init(rawValue:)`](namestyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting Time Zone Information

- [`name`](name.md) — The geopolitical region ID that identifies the receiver.
- [`abbreviation`](abbreviation.md) — The abbreviation for the receiver, such as “EDT” (Eastern Daylight Time).
- [`abbreviation(for:)`](abbreviation(for_)~c669c5.md) — Returns the abbreviation for the receiver at a given date.
- [`secondsFromGMT`](secondsfromgmt.md) — The current difference in seconds between the receiver and Greenwich Mean Time.
- [`secondsFromGMT(for:)`](secondsfromgmt(for_)~4d1e2f.md) — Returns the difference in seconds between the receiver and Greenwich Mean Time at a given date.
- [`data`](data.md) — The data that stores the information used by the receiver.
- [`timeZoneDataVersion`](timezonedataversion.md) — Returns the time zone data version.
