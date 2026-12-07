---
title: "init(name:data:)"
path: /documentation/foundation/nstimezone/init(name:data:)
url: https://developer.apple.com/documentation/foundation/nstimezone/init(name:data:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(name:data:)

*Initializer*

Initializes a time zone with a given identifier and time zone data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(name tzName: String, data aData: Data?)
```

## Parameters

- `tzName`: The identifier for the time zone. Providing `nil` for this parameter raises an invalid argument exception.
- `aData`: This parameter is ignored.

## Discussion

As of macOS 10.6, the underlying implementation of this method has been changed to ignore the specified `data` parameter.

> **Important**
>
>  You should not use this method. Instead, use [`init(name:)`](init(name_)~532708.md) to initialize a time zone object with a given name.

## See Also

### Creating Time Zones

- [`init(name:)`](init(name_)~532708.md) — Returns a time zone initialized with a given identifier.
- [`init(abbreviation:)`](init(abbreviation_)~7c0364.md) — Returns the time zone object identified by a given abbreviation.
- [`init(forSecondsFromGMT:)`](init(forsecondsfromgmt_)~735205.md) — Returns a time zone object offset from Greenwich Mean Time by a given number of seconds.
- [`knownTimeZoneNames`](knowntimezonenames.md) — Returns an array of strings listing the IDs of all the time zones known to the system.
- [`abbreviationDictionary`](abbreviationdictionary.md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
