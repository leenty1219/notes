---
title: "InvocationDecoder"
path: /documentation/distributed/distributedactorsystem/invocationdecoder
url: https://developer.apple.com/documentation/distributed/distributedactorsystem/invocationdecoder
kind: associatedtype
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# InvocationDecoder

*Associated Type*

Type of [`DistributedTargetInvocationDecoder`](../distributedtargetinvocationdecoder.md) that should be used when decoding invocations during [`executeDistributedTarget(on:target:invocationDecoder:handler:)`](executedistributedtarget(on_target_invocationdecoder_handler_)~f4b49a.md) calls.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype InvocationDecoder : DistributedTargetInvocationDecoder where Self.InvocationDecoder.SerializationRequirement == Self.InvocationEncoder.SerializationRequirement
```
