---
title: "authorizationViewCreatedAuthorization(_:)"
path: /documentation/objectivec/nsobject-swift.class/authorizationviewcreatedauthorization(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/authorizationviewcreatedauthorization(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.3+"
---

# authorizationViewCreatedAuthorization(_:)

*Instance Method*

Sent to the delegate to indicate the authorization object has been created or changed.

**Availability:** macOS 10.3+

```swift
func authorizationViewCreatedAuthorization(_ view: SFAuthorizationView!)
```

## Discussion

If you have saved a copy of the authorization object for your own purposes, you should discard it and call [`authorization()`](../../securityinterface/sfauthorizationview/authorization().md) for a new authorization object.
