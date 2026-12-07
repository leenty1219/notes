---
title: "currentProcess()"
path: /documentation/foundation/nsappleeventdescriptor/currentprocess()
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/currentprocess()
kind: method
module: Foundation
platforms: "macOS 10.11+"
---

# currentProcess()

*Type Method*

Creates and returns an application address descriptor using the current process.

**Availability:** macOS 10.11+

```swift
class func currentProcess() -> NSAppleEventDescriptor
```

## Discussion

The result is suitable for use as the `targetDescriptor` parameter of `+appleEventWithEventClass:eventID:targetDescriptor:returnID:transactionID:`.
