---
title: "setRegistrationHandler(qos:flags:handler:)"
path: /documentation/dispatch/dispatchsourceprotocol/setregistrationhandler(qos:flags:handler:)
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprotocol/setregistrationhandler(qos:flags:handler:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setRegistrationHandler(qos:flags:handler:)

*Instance Method*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func setRegistrationHandler(qos: DispatchQoS = .unspecified, flags: DispatchWorkItemFlags = [], handler: Self.DispatchSourceHandler?)
```

## See Also

### Installing Event Handlers

- [`setEventHandler(handler:)`](seteventhandler(handler_)~a50d5c.md) — Sets the event handler work item for the dispatch source.
- [`setEventHandler(qos:flags:handler:)`](seteventhandler(qos_flags_handler_)~95c76a.md)
- [`setRegistrationHandler(handler:)`](setregistrationhandler(handler_)~d7bea7.md) — Sets the registration handler work item for the dispatch source.
- [`DispatchSourceProtocol.DispatchSourceHandler`](dispatchsourcehandler.md)
