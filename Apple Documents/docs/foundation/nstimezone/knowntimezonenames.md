---
title: "knownTimeZoneNames"
path: /documentation/foundation/nstimezone/knowntimezonenames
url: https://developer.apple.com/documentation/foundation/nstimezone/knowntimezonenames
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# knownTimeZoneNames

*Type Property*

Returns an array of strings listing the IDs of all the time zones known to the system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var knownTimeZoneNames: [String] { get }
```

## Return Value

An array of strings listing the IDs of all the time zones known to the system.

## Discussion

An array of strings listing the IDs of all the time zones known to the system.

## See Also

### Creating Time Zones

- [`init(name:)`](init(name_)~532708.md) — Returns a time zone initialized with a given identifier.
- [`init(name:data:)`](init(name_data_)~c90e9f.md) — Initializes a time zone with a given identifier and time zone data.
- [`init(abbreviation:)`](init(abbreviation_)~7c0364.md) — Returns the time zone object identified by a given abbreviation.
- [`init(forSecondsFromGMT:)`](init(forsecondsfromgmt_)~735205.md) — Returns a time zone object offset from Greenwich Mean Time by a given number of seconds.
- [`abbreviationDictionary`](abbreviationdictionary.md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
