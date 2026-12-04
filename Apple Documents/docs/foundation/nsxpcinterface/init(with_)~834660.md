---
title: "init(with:)"
path: /documentation/foundation/nsxpcinterface/init(with:)
url: https://developer.apple.com/documentation/foundation/nsxpcinterface/init(with:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(with:)

*Initializer*

Returns an NSXPCInterface instance for a given protocol.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(with protocol: Protocol)
```

## Discussion

Most interfaces do not need any further configuration. Interfaces with collection classes or additional proxy objects should be configured using the other methods in this class.
