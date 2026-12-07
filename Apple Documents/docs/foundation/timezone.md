---
title: "TimeZone"
path: /documentation/foundation/timezone
url: https://developer.apple.com/documentation/foundation/timezone
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# TimeZone

*Structure*

Information about standard time conventions associated with a specific geopolitical region.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct TimeZone
```

## Overview

`TimeZone` defines the behavior of a time zone. Time zone values represent geopolitical regions. Consequently, these values have names for these regions. Time zone values also represent a temporal offset, either plus or minus, from Greenwich Mean Time (GMT) and an abbreviation (such as PST for Pacific Standard Time).

`TimeZone` provides two static functions to get time zone values: `current` and `autoupdatingCurrent`. The `autoupdatingCurrent` time zone automatically tracks updates made by the user.

Note that time zone database entries such as “America/Los_Angeles” are IDs, not names. An example of a time zone name is “Pacific Daylight Time”. Although many `TimeZone` functions include the word “name”, they refer to IDs.

Cocoa does not provide any API to change the time zone of the computer, or of other applications.

## Topics

### Getting the Current Time Zone

- [`autoupdatingCurrent`](timezone/autoupdatingcurrent.md) — The time zone currently used by the system, automatically updating to the user’s current preference.
- [`current`](timezone/current.md) — The time zone currently used by the system.

### Creating a Time Zone

- [`init(secondsFromGMT:)`](timezone/init(secondsfromgmt_)~7aed42.md) — Returns a time zone initialized with a specific number of seconds from GMT.
- [`knownTimeZoneIdentifiers`](timezone/knowntimezoneidentifiers.md) — Returns an array of strings listing the identifier of all the time zones known to the system.
- [`abbreviationDictionary`](timezone/abbreviationdictionary.md) — Returns the mapping of abbreviations to time zone identifiers.

### Getting Time Zone Information

- [`identifier`](timezone/identifier.md) — The geopolitical region identifier that identifies the time zone.
- [`abbreviation(for:)`](timezone/abbreviation(for_)~c669c5.md) — Returns the abbreviation for the time zone at a given date.
- [`secondsFromGMT(for:)`](timezone/secondsfromgmt(for_)~4d1e2f.md) — The current difference in seconds between the time zone and Greenwich Mean Time.
- [`timeZoneDataVersion`](timezone/timezonedataversion.md) — Returns the time zone data version.

### Working with Daylight Savings

- [`isDaylightSavingTime(for:)`](timezone/isdaylightsavingtime(for_)~60ae91.md) — Returns a Boolean value that indicates whether the receiver uses daylight saving time at a given date.
- [`daylightSavingTimeOffset(for:)`](timezone/daylightsavingtimeoffset(for_)~3c8cc8.md) — Returns the daylight saving time offset for a given date.
- [`nextDaylightSavingTimeTransition`](timezone/nextdaylightsavingtimetransition.md) — The date of the next (after the current instant) daylight saving time transition for the time zone.
- [`nextDaylightSavingTimeTransition(after:)`](timezone/nextdaylightsavingtimetransition(after_)~c55969.md) — Returns the next daylight saving time transition after a given date.

### Describing Time Zones

- [`localizedName(for:locale:)`](timezone/localizedname(for_locale_)~1e5127.md) — Returns the name of the receiver localized for a given locale.

### Working with notification messages

- [`TimeZone.SystemTimeZoneDidChangeMessage`](timezone/systemtimezonedidchangemessage.md) — A message the system sends when the system time zone changes.

### Using Reference Types

- [`NSTimeZone`](nstimezone.md) — Information about standard time conventions associated with a specific geopolitical region.

### Initializers

- [`init(abbreviation:)`](timezone/init(abbreviation_)~7c0364.md) — Returns a time zone identified by a given abbreviation.
- [`init(identifier:)`](timezone/init(identifier_)~f2299b.md) — Returns a time zone initialized with a given identifier.

### Type Aliases

- [`TimeZone.NameStyle`](timezone/namestyle.md)

### Type Properties

- [`gmt`](timezone/gmt.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Calendrical Calculations

- [`DateComponents`](datecomponents.md) — A date or time specified in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.
- [`Calendar`](calendar.md) — A definition of the relationships between calendar units and absolute points in time, providing features for calculation and comparison of dates.
