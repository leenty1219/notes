---
title: "CFMessagePortInvalidate(_:)"
path: /documentation/corefoundation/cfmessageportinvalidate(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportinvalidate(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortInvalidate(_:)

*Function*

Invalidates a CFMessagePort object, stopping it from receiving or sending any more messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortInvalidate(_ ms: CFMessagePort!)
```

## Parameters

- `ms`: The message port to invalidate.

## Discussion

Invalidating a message port prevents the port from ever sending or receiving any more messages; the message port is not deallocated, though. If the port has not already been invalidated, the port’s invalidation callback function is invoked, if one has been set with [`CFMessagePortSetInvalidationCallBack(_:_:)`](cfmessageportsetinvalidationcallback(____)~d1aba0.md). The [`CFMessagePortContext`](cfmessageportcontext.md)  `info` information for `ms` is also released, if a release callback was specified in the port’s context structure. Finally, if a run loop source was created for `ms`, the run loop source is also invalidated.

## See Also

### Using a Message Port

- [`CFMessagePortSendRequest(_:_:_:_:_:_:_:)`](cfmessageportsendrequest(______________)~7dccf4.md) — Sends a message to a remote CFMessagePort object.
- [`CFMessagePortSetDispatchQueue(_:_:)`](cfmessageportsetdispatchqueue(____)~ae304d.md) — Schedules callbacks for the specified message port on the specified dispatch queue.
