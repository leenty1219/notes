---
title: "resourceLoader(_:didCancel:)"
path: /documentation/avfoundation/avassetresourceloaderdelegate/resourceloader(_:didcancel:)-1wqin
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloaderdelegate/resourceloader(_:didcancel:)-1wqin
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# resourceLoader(_:didCancel:)

*Instance Method*

Informs the delegate that a prior authentication challenge has been cancelled.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
optional func resourceLoader(_ resourceLoader: AVAssetResourceLoader, didCancel authenticationChallenge: URLAuthenticationChallenge)
```

## Parameters

- `resourceLoader`: The resource loader.
- `authenticationChallenge`: The authentication challenge that has been cancelled.

## See Also

### Processing authentication challenges

- [`resourceLoader(_:shouldWaitForResponseTo:)`](resourceloader(__shouldwaitforresponseto_)~c31150.md) — Tells the delegate that assistance is required of the application to respond to an authentication challenge.
