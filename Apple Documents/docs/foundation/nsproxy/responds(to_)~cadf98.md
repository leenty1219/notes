---
title: "responds(to:)"
path: /documentation/foundation/nsproxy/responds(to:)
url: https://developer.apple.com/documentation/foundation/nsproxy/responds(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# responds(to:)

*Type Method*

Returns a Boolean value that indicates whether the receiving class responds to a given selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func responds(to aSelector: Selector) -> Bool
```

## Parameters

- `aSelector`: A selector.

## Return Value

[`true`](../../swift/true.md) if the receiving class responds to `aSelector` messages, otherwise [`false`](../../swift/false.md).
