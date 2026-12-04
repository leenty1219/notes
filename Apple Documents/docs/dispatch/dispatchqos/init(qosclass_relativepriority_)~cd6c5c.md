---
title: "init(qosClass:relativePriority:)"
path: /documentation/dispatch/dispatchqos/init(qosclass:relativepriority:)
url: https://developer.apple.com/documentation/dispatch/dispatchqos/init(qosclass:relativepriority:)
kind: init
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(qosClass:relativePriority:)

*Initializer*

Creates a new `DispatchQoS` object with the specified QoS class and relative priority.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(qosClass: DispatchQoS.QoSClass, relativePriority: Int)
```

## Parameters

- `qosClass`: The QoS class.

  For possible values, see [`DispatchQoS.QoSClass`](qosclass-swift.enum.md).
- `relativePriority`: The relative priority.

## See Also

### Creating a QoS Structure

- [`DispatchQoS.QoSClass`](qosclass-swift.enum.md) — Quality-of-service classes that specify the priorities for executing tasks.
