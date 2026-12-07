---
title: "isProxy()"
path: /documentation/objectivec/nsobjectprotocol/isproxy()
url: https://developer.apple.com/documentation/objectivec/nsobjectprotocol/isproxy()
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isProxy()

*Instance Method*

Returns a Boolean value that indicates whether the receiver does not descend from [`NSObject`](../nsobject-swift.class.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func isProxy() -> Bool
```

## Return Value

[`NO`](../no.md) if the receiver really descends from [`NSObject`](../nsobject-swift.class.md), otherwise [`YES`](../yes.md).

## Discussion

This method is necessary because sending [`isKind(of:)`](iskind(of_)~e11286.md) or [`isMember(of:)`](ismember(of_)~8168a8.md) to an [`NSProxy`](../../foundation/nsproxy.md) object will test the object the proxy stands in for, not the proxy itself. Use this method to test if the receiver is a proxy (or a member of some other root class).
