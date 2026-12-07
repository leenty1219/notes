---
title: "stopMonitoringVisits()"
path: /documentation/corelocation/cllocationmanager/stopmonitoringvisits()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/stopmonitoringvisits()
kind: method
module: Core Location
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# stopMonitoringVisits()

*Instance Method*

Stops the delivery of visit-related events.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
func stopMonitoringVisits()
```

## Discussion

Calling this method disables the delivery of visit-related events for your app. If a compatible iPad or iPhone app calls this method when running in visionOS, the method does nothing.

## See Also

### Running the visits location service

- [`startMonitoringVisits()`](startmonitoringvisits().md) — Starts the delivery of visit-related events.
