---
title: "resourceLoader(_:shouldWaitForResponseTo:)"
path: /documentation/avfoundation/avassetresourceloaderdelegate/resourceloader(_:shouldwaitforresponseto:)
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloaderdelegate/resourceloader(_:shouldwaitforresponseto:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# resourceLoader(_:shouldWaitForResponseTo:)

*Instance Method*

Tells the delegate that assistance is required of the application to respond to an authentication challenge.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
optional func resourceLoader(_ resourceLoader: AVAssetResourceLoader, shouldWaitForResponseTo authenticationChallenge: URLAuthenticationChallenge) -> Bool
```

## Parameters

- `resourceLoader`: The resource loader.
- `authenticationChallenge`: The authentication challenge.

## Return Value

[`true`](../../swift/true.md) if the resource loader should wait for a response to the authentication challenge; otherwise [`false`](../../swift/false.md).

## Discussion

Delegates receive this message when assistance is required of the application to respond to an authentication challenge.

Return [`true`](../../swift/true.md) if you expect a response either subsequently or immediately to the authenticationChallenger object’s sender.

If you intend to respond to the authentication challenge after your handling of `resourceLoader:shouldWaitForResponseToAuthenticationChallenge:` returns, you must retain the authenticationChallenge until after your response has been made.

## See Also

### Processing authentication challenges

- [`resourceLoader(_:didCancel:)`](resourceloader(__didcancel_)-1wqin~76a6ff.md) — Informs the delegate that a prior authentication challenge has been cancelled.
