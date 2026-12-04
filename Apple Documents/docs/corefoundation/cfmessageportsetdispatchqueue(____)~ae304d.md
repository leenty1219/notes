---
title: "CFMessagePortSetDispatchQueue(_:_:)"
path: /documentation/corefoundation/cfmessageportsetdispatchqueue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportsetdispatchqueue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFMessagePortSetDispatchQueue(_:_:)

*Function*

Schedules callbacks for the specified message port on the specified dispatch queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFMessagePortSetDispatchQueue(_ ms: CFMessagePort!, _ queue: dispatch_queue_t!)
```

## Parameters

- `ms`: The message port to schedule.
- `queue`: The libdispatch queue.

## See Also

### Using a Message Port

- [`CFMessagePortInvalidate(_:)`](cfmessageportinvalidate(__)~92e2f8.md) — Invalidates a CFMessagePort object, stopping it from receiving or sending any more messages.
- [`CFMessagePortSendRequest(_:_:_:_:_:_:_:)`](cfmessageportsendrequest(______________)~7dccf4.md) — Sends a message to a remote CFMessagePort object.
