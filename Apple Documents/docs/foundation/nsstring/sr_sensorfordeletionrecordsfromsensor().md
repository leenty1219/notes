---
title: "sr_sensorForDeletionRecordsFromSensor()"
path: /documentation/foundation/nsstring/sr_sensorfordeletionrecordsfromsensor()
url: https://developer.apple.com/documentation/foundation/nsstring/sr_sensorfordeletionrecordsfromsensor()
kind: method
module: Foundation
platforms: "iOS 14.0+ (deprecated 27.0), iPadOS 14.0+ (deprecated 27.0), Mac Catalyst 14.0+ (deprecated 27.0)"
---

# sr_sensorForDeletionRecordsFromSensor()

*Instance Method*

**Availability:** iOS 14.0+ (deprecated 27.0), iPadOS 14.0+ (deprecated 27.0), Mac Catalyst 14.0+ (deprecated 27.0)

```swift
func sr_sensorForDeletionRecordsFromSensor() -> SRSensor?
```

## Return Value

May return nil if there is no deletion record available for this sensor

## Discussion

Returns a sensor stream that contains deletion records of the sensor

This sensor stream should only be used for fetching. All other operations will be ignored. Deletion records share the recording and authorization state with their parent sensor.
