---
title: "stopUpdates()"
path: /documentation/coremotion/cmpedometer/stopupdates()
url: https://developer.apple.com/documentation/coremotion/cmpedometer/stopupdates()
kind: method
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# stopUpdates()

*Instance Method*

Stops the delivery of recent pedestrian data updates to your app.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
func stopUpdates()
```

## Discussion

Use this method to stop the delivery of continuous updates that were initiated by a call to the [`startUpdates(from:withHandler:)`](startupdates(from_withhandler_)~021099.md) method.

## See Also

### Gathering Live Pedometer Data

- [`startUpdates(from:withHandler:)`](startupdates(from_withhandler_)~021099.md) — Starts the delivery of recent pedestrian-related data to your app.
- [`startEventUpdates(handler:)`](starteventupdates(handler_)~7a20f4.md) — Starts the delivery of pedometer events to your app.
- [`stopEventUpdates()`](stopeventupdates().md) — Stops the delivery of pedometer events to your app.
- [`CMPedometerHandler`](../cmpedometerhandler.md) — A block for processing pedometer-related data.
- [`CMPedometerEventHandler`](../cmpedometereventhandler.md) — A block for processing pedometer events.
