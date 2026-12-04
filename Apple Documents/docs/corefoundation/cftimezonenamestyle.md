---
title: "CFTimeZoneNameStyle"
path: /documentation/corefoundation/cftimezonenamestyle
url: https://developer.apple.com/documentation/corefoundation/cftimezonenamestyle
kind: enum
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFTimeZoneNameStyle

*Enumeration*

Index type for constants used to specify styles of time zone names.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CFTimeZoneNameStyle
```

## Overview

For values, see [Time Zone Name Styles](time_zone_name_styles.md)

## Topics

### Enumeration Cases

- [`CFTimeZoneNameStyle.daylightSaving`](cftimezonenamestyle/daylightsaving.md) — Specifies the daylight saving name style; for example, “Central Daylight Time” for the Central time zone.
- [`CFTimeZoneNameStyle.generic`](cftimezonenamestyle/generic.md) — Specifies the generic name style, which does not distinguish between daylight saving and standard time; for example, “Central Time” for the Central time zone.
- [`CFTimeZoneNameStyle.shortDaylightSaving`](cftimezonenamestyle/shortdaylightsaving.md) — Specifies the short daylight saving name style; for example, “CDT” for the Central time zone.
- [`CFTimeZoneNameStyle.shortGeneric`](cftimezonenamestyle/shortgeneric.md) — Specifies the short generic name style, which does not distinguish between daylight saving and standard time; for example, “CT” for the Central time zone.
- [`CFTimeZoneNameStyle.shortStandard`](cftimezonenamestyle/shortstandard.md) — Specifies the short standard name style; for example, “CST” for the Central time zone.
- [`CFTimeZoneNameStyle.standard`](cftimezonenamestyle/standard.md) — Specifies the standard name style; for example, “Central Standard Time” for the Central time zone.

### Initializers

- [`init(rawValue:)`](cftimezonenamestyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
