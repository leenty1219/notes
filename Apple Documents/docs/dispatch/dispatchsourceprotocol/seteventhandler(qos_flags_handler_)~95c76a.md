---
title: "setEventHandler(qos:flags:handler:)"
path: /documentation/dispatch/dispatchsourceprotocol/seteventhandler(qos:flags:handler:)
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprotocol/seteventhandler(qos:flags:handler:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setEventHandler(qos:flags:handler:)

*Instance Method*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func setEventHandler(qos: DispatchQoS = .unspecified, flags: DispatchWorkItemFlags = [], handler: Self.DispatchSourceHandler?)
```

## See Also

### Installing Event Handlers

- [`setEventHandler(handler:)`](seteventhandler(handler_)~a50d5c.md) — Sets the event handler work item for the dispatch source.
- [`setRegistrationHandler(handler:)`](setregistrationhandler(handler_)~d7bea7.md) — Sets the registration handler work item for the dispatch source.
- [`setRegistrationHandler(qos:flags:handler:)`](setregistrationhandler(qos_flags_handler_)~227c65.md)
- [`DispatchSourceProtocol.DispatchSourceHandler`](dispatchsourcehandler.md)
