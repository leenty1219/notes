---
title: "stopMonitoringSignificantLocationChanges()"
path: /documentation/corelocation/cllocationmanager/stopmonitoringsignificantlocationchanges()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/stopmonitoringsignificantlocationchanges()
kind: method
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+"
---

# stopMonitoringSignificantLocationChanges()

*Instance Method*

Stops the delivery of location events based on significant location changes.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+

```swift
func stopMonitoringSignificantLocationChanges()
```

## Discussion

Use this method to stop the delivery of location events that was started using the [`startMonitoringSignificantLocationChanges()`](startmonitoringsignificantlocationchanges().md) method. If a compatible iPad or iPhone app calls this method when running in visionOS, the method does nothing.

## See Also

### Running the significant change location service

- [`startMonitoringSignificantLocationChanges()`](startmonitoringsignificantlocationchanges().md) — Starts the generation of updates based on significant location changes.
