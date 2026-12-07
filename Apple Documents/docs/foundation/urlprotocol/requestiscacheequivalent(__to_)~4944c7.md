---
title: "requestIsCacheEquivalent(_:to:)"
path: /documentation/foundation/urlprotocol/requestiscacheequivalent(_:to:)
url: https://developer.apple.com/documentation/foundation/urlprotocol/requestiscacheequivalent(_:to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requestIsCacheEquivalent(_:to:)

*Type Method*

A Boolean value indicating whether two requests are equivalent for cache purposes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func requestIsCacheEquivalent(_ a: URLRequest, to b: URLRequest) -> Bool
```

## Parameters

- `a`: The request to compare with `bRequest`.
- `b`: The request to compare with `aRequest`.

## Return Value

[`true`](../../swift/true.md) if `aRequest` and `bRequest` are equivalent for cache purposes, [`false`](../../swift/false.md) otherwise.

## Discussion

Requests are considered equivalent for cache purposes if and only if they would be handled by the same protocol and that protocol declares them equivalent after performing implementation-specific checks.

The [`URLProtocol`](../urlprotocol.md) implementation of this method compares the URLs of the requests to determine if the requests should be considered equivalent. Subclasses can override this method to provide protocol-specific comparisons.
