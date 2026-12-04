---
title: "setEventHandler(handler:)"
path: /documentation/dispatch/dispatchsourceprotocol/seteventhandler(handler:)
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprotocol/seteventhandler(handler:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# setEventHandler(handler:)

*Instance Method*

Sets the event handler work item for the dispatch source.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func setEventHandler(handler: DispatchWorkItem)
```

## Parameters

- `handler`: The event handler block to submit to the source’s target queue.

## Discussion

The event handler (if specified) is submitted to the source’s target queue in response to the arrival of an event.

## See Also

### Installing Event Handlers

- [`setEventHandler(qos:flags:handler:)`](seteventhandler(qos_flags_handler_)~95c76a.md)
- [`setRegistrationHandler(handler:)`](setregistrationhandler(handler_)~d7bea7.md) — Sets the registration handler work item for the dispatch source.
- [`setRegistrationHandler(qos:flags:handler:)`](setregistrationhandler(qos_flags_handler_)~227c65.md)
- [`DispatchSourceProtocol.DispatchSourceHandler`](dispatchsourcehandler.md)
