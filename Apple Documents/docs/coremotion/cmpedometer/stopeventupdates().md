---
title: "stopEventUpdates()"
path: /documentation/coremotion/cmpedometer/stopeventupdates()
url: https://developer.apple.com/documentation/coremotion/cmpedometer/stopeventupdates()
kind: method
module: Core Motion
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, watchOS 3.0+"
---

# stopEventUpdates()

*Instance Method*

Stops the delivery of pedometer events to your app.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, watchOS 3.0+

```swift
func stopEventUpdates()
```

## See Also

### Gathering Live Pedometer Data

- [`startUpdates(from:withHandler:)`](startupdates(from_withhandler_)~021099.md) — Starts the delivery of recent pedestrian-related data to your app.
- [`stopUpdates()`](stopupdates().md) — Stops the delivery of recent pedestrian data updates to your app.
- [`startEventUpdates(handler:)`](starteventupdates(handler_)~7a20f4.md) — Starts the delivery of pedometer events to your app.
- [`CMPedometerHandler`](../cmpedometerhandler.md) — A block for processing pedometer-related data.
- [`CMPedometerEventHandler`](../cmpedometereventhandler.md) — A block for processing pedometer events.
