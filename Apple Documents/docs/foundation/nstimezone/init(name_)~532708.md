---
title: "init(name:)"
path: /documentation/foundation/nstimezone/init(name:)
url: https://developer.apple.com/documentation/foundation/nstimezone/init(name:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(name:)

*Initializer*

Returns a time zone initialized with a given identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(name tzName: String)
```

## Parameters

- `tzName`: The identifier for the time zone. Providing `nil` for this parameter raises an invalid argument exception.

## Return Value

A time zone object initialized with the identifier `tzName`.

## Discussion

If `tzName` is a known identifier, this method calls [`init(name:data:)`](init(name_data_)~c90e9f.md) with the appropriate data object.

## See Also

### Creating Time Zones

- [`init(name:data:)`](init(name_data_)~c90e9f.md) — Initializes a time zone with a given identifier and time zone data.
- [`init(abbreviation:)`](init(abbreviation_)~7c0364.md) — Returns the time zone object identified by a given abbreviation.
- [`init(forSecondsFromGMT:)`](init(forsecondsfromgmt_)~735205.md) — Returns a time zone object offset from Greenwich Mean Time by a given number of seconds.
- [`knownTimeZoneNames`](knowntimezonenames.md) — Returns an array of strings listing the IDs of all the time zones known to the system.
- [`abbreviationDictionary`](abbreviationdictionary.md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
