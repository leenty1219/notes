---
title: "maximumCount"
path: /documentation/healthkit/hkheartbeatseriesbuilder/maximumcount
url: https://developer.apple.com/documentation/healthkit/hkheartbeatseriesbuilder/maximumcount
kind: property
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# maximumCount

*Type Property*

The maximum number of heartbeats you can add to the sample.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var maximumCount: Int { get }
```

## Discussion

After reaching the maximum count, any attempt to call the [`addHeartbeatWithTimeInterval(sinceSeriesStartDate:precededByGap:completion:)`](addheartbeatwithtimeinterval(sinceseriesstartdate_precededbygap_completion_)~00bb2b.md) method fails.

## See Also

### Creating a Heartbeat Series Builder

- [`init(healthStore:device:start:)`](init(healthstore_device_start_)~0f53a4.md) — Creates a new heartbeat series builder.
