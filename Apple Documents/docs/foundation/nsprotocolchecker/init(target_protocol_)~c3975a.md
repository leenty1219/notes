---
title: "init(target:protocol:)"
path: /documentation/foundation/nsprotocolchecker/init(target:protocol:)
url: https://developer.apple.com/documentation/foundation/nsprotocolchecker/init(target:protocol:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(target:protocol:)

*Initializer*

Initializes a newly allocated `NSProtocolChecker` instance that will forward any messages in `aProtocol` to `anObject`, the protocol checker’s target.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(target anObject: NSObject, protocol aProtocol: Protocol)
```

## Discussion

Thus, the checker can be vended in lieu of `anObject` to restrict the messages that can be sent to `anObject`. If `anObject` is allowed to be freed or dereferenced by clients, the `free` method should be included in `aProtocol`.
