---
title: "startAccelerometerUpdates(handler:)"
path: /documentation/coremotion/cmbatchedsensormanager/startaccelerometerupdates(handler:)
url: https://developer.apple.com/documentation/coremotion/cmbatchedsensormanager/startaccelerometerupdates(handler:)
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+, watchOS 10.0+"
---

# startAccelerometerUpdates(handler:)

*Instance Method*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+, watchOS 10.0+

```swift
func startAccelerometerUpdates(handler: @escaping ([CMAccelerometerData]?, (any Error)?) -> Void)
```

## See Also

### Collecting accelerometer data

- [`startAccelerometerUpdates()`](startaccelerometerupdates().md)
- [`stopAccelerometerUpdates()`](stopaccelerometerupdates().md)
- [`accelerometerBatch`](accelerometerbatch.md)
- [`accelerometerUpdates()`](accelerometerupdates().md)
- [`CMBatchedSensorManager.AccelerometerUpdates`](accelerometerupdates.md)
- [`isAccelerometerActive`](isaccelerometeractive.md)
