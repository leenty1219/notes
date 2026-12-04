---
title: "sendPort"
path: /documentation/foundation/portmessage/sendport
url: https://developer.apple.com/documentation/foundation/portmessage/sendport
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# sendPort

*Instance Property*

For an outgoing message, returns the port the receiver will send itself through. For an incoming message, returns the port replies to the receiver should be sent through.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var sendPort: Port? { get }
```

## Return Value

For an outgoing message, the port the receiver will send itself through when it receives a [`send(before:)`](send(before_)~18a9c6.md) message. For an incoming message, the port replies to the receiver should be sent through.

## See Also

### Getting the Ports

- [`receivePort`](receiveport.md) — For an outgoing message, returns the port on which replies to the receiver will arrive. For an incoming message, returns the port the receiver did arrive on.
