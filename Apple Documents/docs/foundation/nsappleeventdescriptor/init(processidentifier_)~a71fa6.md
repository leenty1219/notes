---
title: "init(processIdentifier:)"
path: /documentation/foundation/nsappleeventdescriptor/init(processidentifier:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/init(processidentifier:)
kind: init
module: Foundation
platforms: "macOS 10.11+"
---

# init(processIdentifier:)

*Initializer*

Creates and returns an application address descriptor using the specified process identifier.

**Availability:** macOS 10.11+

```swift
init(processIdentifier: pid_t)
```

## Discussion

The result is suitable for use as the `targetDescriptor` parameter of `+appleEventWithEventClass:eventID:targetDescriptor:returnID:transactionID:`.
