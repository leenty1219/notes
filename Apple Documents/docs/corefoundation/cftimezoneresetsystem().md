---
title: "CFTimeZoneResetSystem()"
path: /documentation/corefoundation/cftimezoneresetsystem()
url: https://developer.apple.com/documentation/corefoundation/cftimezoneresetsystem()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneResetSystem()

*Function*

Clears the previously determined system time zone, if any.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneResetSystem()
```

## Discussion

If the default time zone is set to the same value as the system time zone or has not been explicitly set, this function clears it as well.

Subsequent calls to [`CFTimeZoneCopySystem()`](cftimezonecopysystem().md) will attempt to re-determine the system time zone.

## See Also

### System and Default Time Zones and Information

- [`CFTimeZoneCopyAbbreviationDictionary()`](cftimezonecopyabbreviationdictionary().md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
- [`CFTimeZoneCopyAbbreviation(_:_:)`](cftimezonecopyabbreviation(____)~45c0ce.md) — Returns the abbreviation of a time zone at a specified date.
- [`CFTimeZoneCopyDefault()`](cftimezonecopydefault().md) — Returns the default time zone set for your application.
- [`CFTimeZoneCopySystem()`](cftimezonecopysystem().md) — Returns the time zone currently used by the system.
- [`CFTimeZoneSetDefault(_:)`](cftimezonesetdefault(__)~ef82a3.md) — Sets the default time zone for your application the given time zone.
- [`CFTimeZoneCopyKnownNames()`](cftimezonecopyknownnames().md) — Returns an array of strings containing the names of all the time zones known to the system.
- [`CFTimeZoneSetAbbreviationDictionary(_:)`](cftimezonesetabbreviationdictionary(__)~b5a5b0.md) — Sets the abbreviation dictionary to a given dictionary.
