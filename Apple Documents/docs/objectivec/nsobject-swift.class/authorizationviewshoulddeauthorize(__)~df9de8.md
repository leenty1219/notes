---
title: "authorizationViewShouldDeauthorize(_:)"
path: /documentation/objectivec/nsobject-swift.class/authorizationviewshoulddeauthorize(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/authorizationviewshoulddeauthorize(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.3+"
---

# authorizationViewShouldDeauthorize(_:)

*Instance Method*

Sent to the delegate when a user clicks the open lock icon.

**Availability:** macOS 10.3+

```swift
func authorizationViewShouldDeauthorize(_ view: SFAuthorizationView!) -> Bool
```

## Discussion

The delegate can react to this before deauthorization happens and avoid it by returning [`NO`](../no.md). This delegate method is not called when you call the [`deauthorize(_:)`](../../securityinterface/sfauthorizationview/deauthorize(__)~ce7528.md) method.

## See Also

### Related Documentation

- [`deauthorize(_:)`](../../securityinterface/sfauthorizationview/deauthorize(__)~ce7528.md) — Sets the authorization state to unauthorized and locks the lock icon in the view.
