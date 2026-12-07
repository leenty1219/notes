---
title: "CFTimeZoneGetName(_:)"
path: /documentation/corefoundation/cftimezonegetname(_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonegetname(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneGetName(_:)

*Function*

Returns the geopolitical region name that identifies a given time zone.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneGetName(_ tz: CFTimeZone!) -> CFString!
```

## Parameters

- `tz`: The time zone to analyze.

## Return Value

A string containing the geopolitical region name that identifies `tz`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Getting Information About Time Zones

- [`CFTimeZoneCopyLocalizedName(_:_:_:)`](cftimezonecopylocalizedname(______)~b85e20.md) — Returns the localized name of a given time zone.
- [`CFTimeZoneGetSecondsFromGMT(_:_:)`](cftimezonegetsecondsfromgmt(____)~c551e7.md) — Returns the difference in seconds between the receiver and Greenwich Mean Time (GMT) at the specified date.
- [`CFTimeZoneGetData(_:)`](cftimezonegetdata(__)~40d345.md) — Returns the data that stores the information used by a time zone.
