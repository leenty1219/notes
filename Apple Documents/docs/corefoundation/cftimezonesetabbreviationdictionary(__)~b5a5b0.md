---
title: "CFTimeZoneSetAbbreviationDictionary(_:)"
path: /documentation/corefoundation/cftimezonesetabbreviationdictionary(_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonesetabbreviationdictionary(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneSetAbbreviationDictionary(_:)

*Function*

Sets the abbreviation dictionary to a given dictionary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneSetAbbreviationDictionary(_ dict: CFDictionary!)
```

## Parameters

- `dict`: A dictionary containing key-value pairs for looking up time zone names given their abbreviations. The keys should be CFString objects containing the abbreviations; the values should be CFString objects containing their corresponding geopolitical region names.

## See Also

### System and Default Time Zones and Information

- [`CFTimeZoneCopyAbbreviationDictionary()`](cftimezonecopyabbreviationdictionary().md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
- [`CFTimeZoneCopyAbbreviation(_:_:)`](cftimezonecopyabbreviation(____)~45c0ce.md) — Returns the abbreviation of a time zone at a specified date.
- [`CFTimeZoneCopyDefault()`](cftimezonecopydefault().md) — Returns the default time zone set for your application.
- [`CFTimeZoneCopySystem()`](cftimezonecopysystem().md) — Returns the time zone currently used by the system.
- [`CFTimeZoneSetDefault(_:)`](cftimezonesetdefault(__)~ef82a3.md) — Sets the default time zone for your application the given time zone.
- [`CFTimeZoneCopyKnownNames()`](cftimezonecopyknownnames().md) — Returns an array of strings containing the names of all the time zones known to the system.
- [`CFTimeZoneResetSystem()`](cftimezoneresetsystem().md) — Clears the previously determined system time zone, if any.
