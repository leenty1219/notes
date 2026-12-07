---
title: "init(applicationURL:)"
path: /documentation/foundation/nsappleeventdescriptor/init(applicationurl:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/init(applicationurl:)
kind: init
module: Foundation
platforms: "macOS 10.11+"
---

# init(applicationURL:)

*Initializer*

Creates and returns an application address descriptor using the specified application URL.

**Availability:** macOS 10.11+

```swift
init(applicationURL: URL)
```

## Discussion

The result is suitable for use as the `targetDescriptor` parameter of `+appleEventWithEventClass:eventID:targetDescriptor:returnID:transactionID:`.
