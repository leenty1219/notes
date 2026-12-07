---
title: "init(forSecondsFromGMT:)"
path: /documentation/foundation/nstimezone/init(forsecondsfromgmt:)
url: https://developer.apple.com/documentation/foundation/nstimezone/init(forsecondsfromgmt:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forSecondsFromGMT:)

*Initializer*

Returns a time zone object offset from Greenwich Mean Time by a given number of seconds.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(forSecondsFromGMT seconds: Int)
```

## Parameters

- `seconds`: The number of seconds by which the new time zone is offset from GMT.

## Return Value

A time zone object offset from Greenwich Mean Time by `seconds`.

## Discussion

The name of the new time zone is GMT +/– the offset, in hours and minutes. Time zones created with this method never have daylight savings, and the offset is constant no matter the date.

## See Also

### Creating Time Zones

- [`init(name:)`](init(name_)~532708.md) — Returns a time zone initialized with a given identifier.
- [`init(name:data:)`](init(name_data_)~c90e9f.md) — Initializes a time zone with a given identifier and time zone data.
- [`init(abbreviation:)`](init(abbreviation_)~7c0364.md) — Returns the time zone object identified by a given abbreviation.
- [`knownTimeZoneNames`](knowntimezonenames.md) — Returns an array of strings listing the IDs of all the time zones known to the system.
- [`abbreviationDictionary`](abbreviationdictionary.md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
