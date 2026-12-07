---
title: "CFTimeZoneSetDefault(_:)"
path: /documentation/corefoundation/cftimezonesetdefault(_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonesetdefault(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneSetDefault(_:)

*Function*

Sets the default time zone for your application the given time zone.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneSetDefault(_ tz: CFTimeZone!)
```

## Parameters

- `tz`: The time zone to use as default.

## Discussion

There can be only one default time zone, so by setting a new default time zone, you lose the previous one.

## See Also

### System and Default Time Zones and Information

- [`CFTimeZoneCopyAbbreviationDictionary()`](cftimezonecopyabbreviationdictionary().md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
- [`CFTimeZoneCopyAbbreviation(_:_:)`](cftimezonecopyabbreviation(____)~45c0ce.md) — Returns the abbreviation of a time zone at a specified date.
- [`CFTimeZoneCopyDefault()`](cftimezonecopydefault().md) — Returns the default time zone set for your application.
- [`CFTimeZoneCopySystem()`](cftimezonecopysystem().md) — Returns the time zone currently used by the system.
- [`CFTimeZoneCopyKnownNames()`](cftimezonecopyknownnames().md) — Returns an array of strings containing the names of all the time zones known to the system.
- [`CFTimeZoneResetSystem()`](cftimezoneresetsystem().md) — Clears the previously determined system time zone, if any.
- [`CFTimeZoneSetAbbreviationDictionary(_:)`](cftimezonesetabbreviationdictionary(__)~b5a5b0.md) — Sets the abbreviation dictionary to a given dictionary.
