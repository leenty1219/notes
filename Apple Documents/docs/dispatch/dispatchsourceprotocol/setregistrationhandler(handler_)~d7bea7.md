---
title: "setRegistrationHandler(handler:)"
path: /documentation/dispatch/dispatchsourceprotocol/setregistrationhandler(handler:)
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprotocol/setregistrationhandler(handler:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# setRegistrationHandler(handler:)

*Instance Method*

Sets the registration handler work item for the dispatch source.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func setRegistrationHandler(handler: DispatchWorkItem)
```

## Parameters

- `handler`: The event handler block to submit to the source’s target queue.

## Discussion

The registration handler (if specified) is submitted to the source’s target queue as soon as the source has been fully set up and is ready to start delivering events. The set up of a dispatch source’s underlying event-delivery mechanism occurs asynchronously.

Installing a registration handler is a way to be notified when that set up is complete and the dispatch source is ready to start delivering events. After your operation handler is executed, the dispatch source uninstalls it. As such, registration handlers are executed only once after you resume the dispatch source. If you set a registration handler on a dispatch source that is already set-up and running, the handler is invoked immediately.

## See Also

### Installing Event Handlers

- [`setEventHandler(handler:)`](seteventhandler(handler_)~a50d5c.md) — Sets the event handler work item for the dispatch source.
- [`setEventHandler(qos:flags:handler:)`](seteventhandler(qos_flags_handler_)~95c76a.md)
- [`setRegistrationHandler(qos:flags:handler:)`](setregistrationhandler(qos_flags_handler_)~227c65.md)
- [`DispatchSourceProtocol.DispatchSourceHandler`](dispatchsourcehandler.md)
