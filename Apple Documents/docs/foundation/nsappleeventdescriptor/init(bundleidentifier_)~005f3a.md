---
title: "init(bundleIdentifier:)"
path: /documentation/foundation/nsappleeventdescriptor/init(bundleidentifier:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/init(bundleidentifier:)
kind: init
module: Foundation
platforms: "macOS 10.11+"
---

# init(bundleIdentifier:)

*Initializer*

Creates and returns an application address descriptor using the specified bundle identifier.

**Availability:** macOS 10.11+

```swift
init(bundleIdentifier: String)
```

## Discussion

The result is suitable for use as the `targetDescriptor` parameter of `+appleEventWithEventClass:eventID:targetDescriptor:returnID:transactionID:`.
