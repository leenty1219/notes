---
title: "SerializationRequirement"
path: /documentation/distributed/distributedactorsystem/serializationrequirement
url: https://developer.apple.com/documentation/distributed/distributedactorsystem/serializationrequirement
kind: associatedtype
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SerializationRequirement

*Associated Type*

The serialization requirement that will be applied to all distributed targets used with this system.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype SerializationRequirement where Self.SerializationRequirement == Self.InvocationDecoder.SerializationRequirement
```
