---
title: "SerializationRequirement"
path: /documentation/distributed/distributedactor/serializationrequirement
url: https://developer.apple.com/documentation/distributed/distributedactor/serializationrequirement
kind: associatedtype
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SerializationRequirement

*Associated Type*

The serialization requirement to apply to all distributed declarations inside the actor.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype SerializationRequirement where Self.SerializationRequirement == Self.ActorSystem.SerializationRequirement
```
