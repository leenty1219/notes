---
title: "supportsSecureCoding"
path: /documentation/foundation/nsurlrequest/supportssecurecoding
url: https://developer.apple.com/documentation/foundation/nsurlrequest/supportssecurecoding
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# supportsSecureCoding

*Type Property*

A Boolean value indicating whether the [`NSURLRequest`](../nsurlrequest.md) implements the [`NSSecureCoding`](../nssecurecoding.md) protocol.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var supportsSecureCoding: Bool { get }
```

## Return Value

[`true`](../../swift/true.md) to indicate that `NSURLRequest` implements the [`NSSecureCoding`](../nssecurecoding.md) protocol.
