---
title: "ActorSystem"
path: /documentation/distributed/distributedactor/actorsystem-swift.associatedtype
url: https://developer.apple.com/documentation/distributed/distributedactor/actorsystem-swift.associatedtype
kind: associatedtype
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ActorSystem

*Associated Type*

The type of transport used to communicate with actors of this type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype ActorSystem : DistributedActorSystem where Self.ID == Self.ActorSystem.ActorID
```
