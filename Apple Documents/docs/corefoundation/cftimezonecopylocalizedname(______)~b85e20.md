---
title: "CFTimeZoneCopyLocalizedName(_:_:_:)"
path: /documentation/corefoundation/cftimezonecopylocalizedname(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonecopylocalizedname(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFTimeZoneCopyLocalizedName(_:_:_:)

*Function*

Returns the localized name of a given time zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFTimeZoneCopyLocalizedName(_ tz: CFTimeZone!, _ style: CFTimeZoneNameStyle, _ locale: CFLocale!) -> CFString!
```

## Parameters

- `tz`: The time zone to analyze.
- `style`: The style for the returned name.
- `locale`: The locale for which to localize the returned name.

## Return Value

The name of `tz` localized for `locale`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting Information About Time Zones

- [`CFTimeZoneGetName(_:)`](cftimezonegetname(__)~94fceb.md) — Returns the geopolitical region name that identifies a given time zone.
- [`CFTimeZoneGetSecondsFromGMT(_:_:)`](cftimezonegetsecondsfromgmt(____)~c551e7.md) — Returns the difference in seconds between the receiver and Greenwich Mean Time (GMT) at the specified date.
- [`CFTimeZoneGetData(_:)`](cftimezonegetdata(__)~40d345.md) — Returns the data that stores the information used by a time zone.
