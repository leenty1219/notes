---
title: "SerializationRequirement"
path: /documentation/distributed/distributedtargetinvocationdecoder/serializationrequirement
url: https://developer.apple.com/documentation/distributed/distributedtargetinvocationdecoder/serializationrequirement
kind: associatedtype
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SerializationRequirement

*Associated Type*

The serialization requirement that the types passed to `decodeNextArgument` are required to conform to. The type returned by `decodeReturnType` is also expected to conform to this associated type requirement.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype SerializationRequirement
```
