---
title: "registerForConnectionEvents(options:)"
path: /documentation/corebluetooth/cbcentralmanager/registerforconnectionevents(options:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/registerforconnectionevents(options:)
kind: method
module: Core Bluetooth
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# registerForConnectionEvents(options:)

*Instance Method*

Register for an event notification when the central manager makes a connection matching the given options.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func registerForConnectionEvents(options: [CBConnectionEventMatchingOption : Any]? = nil)
```

## Parameters

- `options`: A dictionary that specifies options for connection events. See [Peripheral Connection Options](../peripheral-connection-options.md) for a list of possible options.

## Discussion

When the central manager makes a connection that matches the options, it calls the delegate’s [`centralManager(_:connectionEventDidOccur:for:)`](../cbcentralmanagerdelegate/centralmanager(__connectioneventdidoccur_for_)~762518.md) method.

## See Also

### Receiving Connection Events

- [Peripheral Connection Options](../peripheral-connection-options.md) — Keys used to pass options when connecting to a peripheral.
- [`CBConnectionEvent`](../cbconnectionevent.md) — A change to the connection state of a peer.
- [`CBConnectionEventMatchingOption`](../cbconnectioneventmatchingoption.md) — A set of options to use when registering for connection events.
