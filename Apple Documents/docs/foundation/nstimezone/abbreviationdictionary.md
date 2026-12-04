---
title: "abbreviationDictionary"
path: /documentation/foundation/nstimezone/abbreviationdictionary
url: https://developer.apple.com/documentation/foundation/nstimezone/abbreviationdictionary
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# abbreviationDictionary

*Type Property*

Returns a dictionary holding the mappings of time zone abbreviations to time zone names.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var abbreviationDictionary: [String : String] { get set }
```

## Return Value

A dictionary holding the mappings of time zone abbreviations to time zone names.

## Discussion

Note that more than one time zone may have the same abbreviation—for example, US/Pacific and Canada/Pacific both use the abbreviation “PST.” In these cases, [`abbreviationDictionary`](abbreviationdictionary.md) chooses a single name to map the abbreviation to.

## See Also

### Creating Time Zones

- [`init(name:)`](init(name_)~532708.md) — Returns a time zone initialized with a given identifier.
- [`init(name:data:)`](init(name_data_)~c90e9f.md) — Initializes a time zone with a given identifier and time zone data.
- [`init(abbreviation:)`](init(abbreviation_)~7c0364.md) — Returns the time zone object identified by a given abbreviation.
- [`init(forSecondsFromGMT:)`](init(forsecondsfromgmt_)~735205.md) — Returns a time zone object offset from Greenwich Mean Time by a given number of seconds.
- [`knownTimeZoneNames`](knowntimezonenames.md) — Returns an array of strings listing the IDs of all the time zones known to the system.
