---
title: "startEventUpdates(handler:)"
path: /documentation/coremotion/cmpedometer/starteventupdates(handler:)
url: https://developer.apple.com/documentation/coremotion/cmpedometer/starteventupdates(handler:)
kind: method
module: Core Motion
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, watchOS 3.0+"
---

# startEventUpdates(handler:)

*Instance Method*

Starts the delivery of pedometer events to your app.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, watchOS 3.0+

```swift
func startEventUpdates(handler: @escaping CMPedometerEventHandler)
```

## Parameters

- `handler`: The block to execute when a pedometer event is available. This parameter must not be `nil`.

## Discussion

Pedometer events report changes in the user’s pedestrian activity.

## See Also

### Gathering Live Pedometer Data

- [`startUpdates(from:withHandler:)`](startupdates(from_withhandler_)~021099.md) — Starts the delivery of recent pedestrian-related data to your app.
- [`stopUpdates()`](stopupdates().md) — Stops the delivery of recent pedestrian data updates to your app.
- [`stopEventUpdates()`](stopeventupdates().md) — Stops the delivery of pedometer events to your app.
- [`CMPedometerHandler`](../cmpedometerhandler.md) — A block for processing pedometer-related data.
- [`CMPedometerEventHandler`](../cmpedometereventhandler.md) — A block for processing pedometer events.
