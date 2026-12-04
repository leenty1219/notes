---
title: "regionMonitoringDenied"
path: /documentation/corelocation/clerror-swift.struct/regionmonitoringdenied
url: https://developer.apple.com/documentation/corelocation/clerror-swift.struct/regionmonitoringdenied
kind: property
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# regionMonitoringDenied

*Type Property*

A constant that indicates the user denied access to the region monitoring service.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var regionMonitoringDenied: CLError.Code { get }
```

## See Also

### Getting region monitoring errors

- [`regionMonitoringFailure`](regionmonitoringfailure.md) — A constant that indicates the location manager failed to monitor a registered region.
- [`regionMonitoringSetupDelayed`](regionmonitoringsetupdelayed.md) — A constant that indicates Core Location couldn’t initialize the region monitoring feature immediately.
- [`regionMonitoringResponseDelayed`](regionmonitoringresponsedelayed.md) — A constant that indicates Core Location will deliver events but they may be delayed.
