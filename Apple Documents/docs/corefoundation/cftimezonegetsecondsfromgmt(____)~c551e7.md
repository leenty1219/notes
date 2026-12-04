---
title: "CFTimeZoneGetSecondsFromGMT(_:_:)"
path: /documentation/corefoundation/cftimezonegetsecondsfromgmt(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonegetsecondsfromgmt(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneGetSecondsFromGMT(_:_:)

*Function*

Returns the difference in seconds between the receiver and Greenwich Mean Time (GMT) at the specified date.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneGetSecondsFromGMT(_ tz: CFTimeZone!, _ at: CFAbsoluteTime) -> CFTimeInterval
```

## Parameters

- `tz`: The time zone to analyze.
- `at`: The date at which the interval is to be computed.

## Return Value

The difference in seconds between `tz` and GMT at the specified date, `at`.

## See Also

### Getting Information About Time Zones

- [`CFTimeZoneGetName(_:)`](cftimezonegetname(__)~94fceb.md) — Returns the geopolitical region name that identifies a given time zone.
- [`CFTimeZoneCopyLocalizedName(_:_:_:)`](cftimezonecopylocalizedname(______)~b85e20.md) — Returns the localized name of a given time zone.
- [`CFTimeZoneGetData(_:)`](cftimezonegetdata(__)~40d345.md) — Returns the data that stores the information used by a time zone.
