---
title: "abbreviation"
path: /documentation/foundation/nstimezone/abbreviation
url: https://developer.apple.com/documentation/foundation/nstimezone/abbreviation
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# abbreviation

*Instance Property*

The abbreviation for the receiver, such as “EDT” (Eastern Daylight Time).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var abbreviation: String? { get }
```

## Discussion

Invokes [`abbreviation(for:)`](abbreviation(for_)~c669c5.md) with the current date as the argument.

## See Also

### Getting Time Zone Information

- [`name`](name.md) — The geopolitical region ID that identifies the receiver.
- [`abbreviation(for:)`](abbreviation(for_)~c669c5.md) — Returns the abbreviation for the receiver at a given date.
- [`secondsFromGMT`](secondsfromgmt.md) — The current difference in seconds between the receiver and Greenwich Mean Time.
- [`secondsFromGMT(for:)`](secondsfromgmt(for_)~4d1e2f.md) — Returns the difference in seconds between the receiver and Greenwich Mean Time at a given date.
- [`data`](data.md) — The data that stores the information used by the receiver.
- [`timeZoneDataVersion`](timezonedataversion.md) — Returns the time zone data version.
- [`NSTimeZone.NameStyle`](namestyle.md) — Constants you use to specify a style when presenting time zone names.
