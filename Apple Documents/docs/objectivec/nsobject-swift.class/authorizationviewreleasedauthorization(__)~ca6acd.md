---
title: "authorizationViewReleasedAuthorization(_:)"
path: /documentation/objectivec/nsobject-swift.class/authorizationviewreleasedauthorization(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/authorizationviewreleasedauthorization(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.3+"
---

# authorizationViewReleasedAuthorization(_:)

*Instance Method*

Sent to the delegate to indicate that deauthorization is about to occur.

**Availability:** macOS 10.3+

```swift
func authorizationViewReleasedAuthorization(_ view: SFAuthorizationView!)
```

## Discussion

This method is called after deauthorization has been approved (either you called the [`deauthorize(_:)`](../../securityinterface/sfauthorizationview/deauthorize(__)~ce7528.md) method, or the user clicked an open lock icon and the [`authorizationViewShouldDeauthorize(_:)`](authorizationviewshoulddeauthorize(__)~df9de8.md) delegate method did not cancel the operation), and before the user is deauthorized (that is, before the [`authorizationViewDidDeauthorize(_:)`](authorizationviewdiddeauthorize(__)~dd6df8.md) delegate method is called).

## See Also

### Related Documentation

- [`deauthorize(_:)`](../../securityinterface/sfauthorizationview/deauthorize(__)~ce7528.md) — Sets the authorization state to unauthorized and locks the lock icon in the view.
