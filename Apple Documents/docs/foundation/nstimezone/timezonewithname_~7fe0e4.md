---
title: "timeZoneWithName:"
path: /documentation/foundation/nstimezone/timezonewithname:
url: https://developer.apple.com/documentation/foundation/nstimezone/timezonewithname:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeZoneWithName:

*Type Method*

Returns the time zone object identified by a given identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) timeZoneWithName:(NSString *) tzName;
```

## Parameters

- `tzName`: The ID for the time zone.

## Return Value

The time zone in the information directory with a name matching `tzName`. Returns `nil` if there is no match for the name.

## See Also

### Creating Time Zones

- [`timeZoneWithName:data:`](timezonewithname_data_~713d54.md) — Returns the time zone with a given identifier whose data has been initialized using given data.
- [`init(name:)`](init(name_)~532708.md) — Returns a time zone initialized with a given identifier.
- [`init(name:data:)`](init(name_data_)~c90e9f.md) — Initializes a time zone with a given identifier and time zone data.
- [`init(abbreviation:)`](init(abbreviation_)~7c0364.md) — Returns the time zone object identified by a given abbreviation.
- [`init(forSecondsFromGMT:)`](init(forsecondsfromgmt_)~735205.md) — Returns a time zone object offset from Greenwich Mean Time by a given number of seconds.
- [`knownTimeZoneNames`](knowntimezonenames.md) — Returns an array of strings listing the IDs of all the time zones known to the system.
- [`abbreviationDictionary`](abbreviationdictionary.md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
