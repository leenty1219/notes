---
title: "CMPedometerEventHandler"
path: /documentation/coremotion/cmpedometereventhandler
url: https://developer.apple.com/documentation/coremotion/cmpedometereventhandler
kind: typealias
module: Core Motion
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 3.0+"
---

# CMPedometerEventHandler

*Type Alias*

A block for processing pedometer events.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 3.0+

```swift
typealias CMPedometerEventHandler = (CMPedometerEvent?, (any Error)?) -> Void
```

## Discussion

You provide a block of this type when requesting pedometer events from a [`CMPedometer`](cmpedometer.md) object. When a new event becomes available, the pedometer object delivers that data to your block for processing. If there was an error retrieving the data, the pedometer object provides an error object instead.

This block has no return value and takes the following parameters.

- **`pedometerEvent`**: A [`CMPedometerEvent`](cmpedometerevent.md) object containing the event information. If there was an error retrieving the data, this parameter is nil.
- **`error`**: An [`NSError`](../foundation/nserror.md) object if there was a problem or `nil` if the pedometer event was retrieved successfully.

## See Also

### Gathering Live Pedometer Data

- [`startUpdates(from:withHandler:)`](cmpedometer/startupdates(from_withhandler_)~021099.md) — Starts the delivery of recent pedestrian-related data to your app.
- [`stopUpdates()`](cmpedometer/stopupdates().md) — Stops the delivery of recent pedestrian data updates to your app.
- [`startEventUpdates(handler:)`](cmpedometer/starteventupdates(handler_)~7a20f4.md) — Starts the delivery of pedometer events to your app.
- [`stopEventUpdates()`](cmpedometer/stopeventupdates().md) — Stops the delivery of pedometer events to your app.
- [`CMPedometerHandler`](cmpedometerhandler.md) — A block for processing pedometer-related data.
