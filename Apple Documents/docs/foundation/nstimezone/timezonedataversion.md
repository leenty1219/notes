---
title: "timeZoneDataVersion"
path: /documentation/foundation/nstimezone/timezonedataversion
url: https://developer.apple.com/documentation/foundation/nstimezone/timezonedataversion
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeZoneDataVersion

*Type Property*

Returns the time zone data version.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var timeZoneDataVersion: String { get }
```

## Return Value

A string containing the time zone data version.

## See Also

### Getting Time Zone Information

- [`name`](name.md) — The geopolitical region ID that identifies the receiver.
- [`abbreviation`](abbreviation.md) — The abbreviation for the receiver, such as “EDT” (Eastern Daylight Time).
- [`abbreviation(for:)`](abbreviation(for_)~c669c5.md) — Returns the abbreviation for the receiver at a given date.
- [`secondsFromGMT`](secondsfromgmt.md) — The current difference in seconds between the receiver and Greenwich Mean Time.
- [`secondsFromGMT(for:)`](secondsfromgmt(for_)~4d1e2f.md) — Returns the difference in seconds between the receiver and Greenwich Mean Time at a given date.
- [`data`](data.md) — The data that stores the information used by the receiver.
- [`NSTimeZone.NameStyle`](namestyle.md) — Constants you use to specify a style when presenting time zone names.
