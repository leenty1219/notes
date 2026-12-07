---
title: "ResultHandler"
path: /documentation/distributed/distributedactorsystem/resulthandler
url: https://developer.apple.com/documentation/distributed/distributedactorsystem/resulthandler
kind: associatedtype
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ResultHandler

*Associated Type*

The type of the result handler which will be offered the results returned by a distributed function invocation called via [`executeDistributedTarget(on:target:invocationDecoder:handler:)`](executedistributedtarget(on_target_invocationdecoder_handler_)~f4b49a.md).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype ResultHandler : DistributedTargetInvocationResultHandler
```
