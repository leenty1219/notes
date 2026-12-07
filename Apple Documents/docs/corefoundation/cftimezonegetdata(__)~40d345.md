---
title: "CFTimeZoneGetData(_:)"
path: /documentation/corefoundation/cftimezonegetdata(_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonegetdata(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneGetData(_:)

*Function*

Returns the data that stores the information used by a time zone.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneGetData(_ tz: CFTimeZone!) -> CFData!
```

## Parameters

- `tz`: The time zone to analyze.

## Return Value

The data used to store `tz`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1). May be `NULL` if the timezone does not have any data or use Olson data for its information.

## See Also

### Getting Information About Time Zones

- [`CFTimeZoneGetName(_:)`](cftimezonegetname(__)~94fceb.md) — Returns the geopolitical region name that identifies a given time zone.
- [`CFTimeZoneCopyLocalizedName(_:_:_:)`](cftimezonecopylocalizedname(______)~b85e20.md) — Returns the localized name of a given time zone.
- [`CFTimeZoneGetSecondsFromGMT(_:_:)`](cftimezonegetsecondsfromgmt(____)~c551e7.md) — Returns the difference in seconds between the receiver and Greenwich Mean Time (GMT) at the specified date.
