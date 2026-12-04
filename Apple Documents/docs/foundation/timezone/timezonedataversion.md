---
title: "timeZoneDataVersion"
path: /documentation/foundation/timezone/timezonedataversion
url: https://developer.apple.com/documentation/foundation/timezone/timezonedataversion
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeZoneDataVersion

*Type Property*

Returns the time zone data version.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var timeZoneDataVersion: String { get }
```

## See Also

### Getting Time Zone Information

- [`identifier`](identifier.md) — The geopolitical region identifier that identifies the time zone.
- [`abbreviation(for:)`](abbreviation(for_)~c669c5.md) — Returns the abbreviation for the time zone at a given date.
- [`secondsFromGMT(for:)`](secondsfromgmt(for_)~4d1e2f.md) — The current difference in seconds between the time zone and Greenwich Mean Time.
