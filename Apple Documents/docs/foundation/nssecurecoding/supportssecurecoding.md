---
title: "supportsSecureCoding"
path: /documentation/foundation/nssecurecoding/supportssecurecoding
url: https://developer.apple.com/documentation/foundation/nssecurecoding/supportssecurecoding
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# supportsSecureCoding

*Type Property*

A Boolean value that indicates whether or not the class supports secure coding.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var supportsSecureCoding: Bool { get }
```

## Discussion

When you write a class that supports secure coding, ensure that this class property’s getter returns [`true`](../../swift/true.md).
