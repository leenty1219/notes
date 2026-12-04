---
title: "readAttribute(withEndpointId:clusterId:attributeId:clientQueue:completion:)"
path: /documentation/matter/mtrattributecachecontainer/readattribute(withendpointid:clusterid:attributeid:clientqueue:completion:)
url: https://developer.apple.com/documentation/matter/mtrattributecachecontainer/readattribute(withendpointid:clusterid:attributeid:clientqueue:completion:)
kind: method
module: Matter
platforms: "iOS 16.1+ (deprecated 16.4), iPadOS 16.1+ (deprecated 16.4), Mac Catalyst 16.1+ (deprecated 16.4), macOS 13.0+ (deprecated 13.3), tvOS 16.1+ (deprecated 16.4), visionOS 1.0+ (deprecated 1.0), watchOS 9.1+ (deprecated 9.4)"
---

# readAttribute(withEndpointId:clusterId:attributeId:clientQueue:completion:)

*Instance Method*

**Availability:** iOS 16.1+ (deprecated 16.4), iPadOS 16.1+ (deprecated 16.4), Mac Catalyst 16.1+ (deprecated 16.4), macOS 13.0+ (deprecated 13.3), tvOS 16.1+ (deprecated 16.4), visionOS 1.0+ (deprecated 1.0), watchOS 9.1+ (deprecated 9.4)

```swift
func readAttribute(withEndpointId endpointId: NSNumber?, clusterId: NSNumber?, attributeId: NSNumber?, clientQueue: dispatch_queue_t, completion: @escaping @Sendable ([[String : Any]]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func readAttribute(withEndpointId endpointId: NSNumber?, clusterId: NSNumber?, attributeId: NSNumber?, clientQueue: dispatch_queue_t) async throws -> [[String : Any]]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*
