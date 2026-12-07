---
title: "CFTimeZoneCopyKnownNames()"
path: /documentation/corefoundation/cftimezonecopyknownnames()
url: https://developer.apple.com/documentation/corefoundation/cftimezonecopyknownnames()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneCopyKnownNames()

*Function*

Returns an array of strings containing the names of all the time zones known to the system.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneCopyKnownNames() -> CFArray!
```

## Return Value

An array containing CFString objects representing all the known time zone names. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### System and Default Time Zones and Information

- [`CFTimeZoneCopyAbbreviationDictionary()`](cftimezonecopyabbreviationdictionary().md) — Returns a dictionary holding the mappings of time zone abbreviations to time zone names.
- [`CFTimeZoneCopyAbbreviation(_:_:)`](cftimezonecopyabbreviation(____)~45c0ce.md) — Returns the abbreviation of a time zone at a specified date.
- [`CFTimeZoneCopyDefault()`](cftimezonecopydefault().md) — Returns the default time zone set for your application.
- [`CFTimeZoneCopySystem()`](cftimezonecopysystem().md) — Returns the time zone currently used by the system.
- [`CFTimeZoneSetDefault(_:)`](cftimezonesetdefault(__)~ef82a3.md) — Sets the default time zone for your application the given time zone.
- [`CFTimeZoneResetSystem()`](cftimezoneresetsystem().md) — Clears the previously determined system time zone, if any.
- [`CFTimeZoneSetAbbreviationDictionary(_:)`](cftimezonesetabbreviationdictionary(__)~b5a5b0.md) — Sets the abbreviation dictionary to a given dictionary.
