---
title: "resourceLoader(_:shouldWaitForRenewalOfRequestedResource:)"
path: /documentation/avfoundation/avassetresourceloaderdelegate/resourceloader(_:shouldwaitforrenewalofrequestedresource:)
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloaderdelegate/resourceloader(_:shouldwaitforrenewalofrequestedresource:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# resourceLoader(_:shouldWaitForRenewalOfRequestedResource:)

*Instance Method*

Tells the delegate when assistance is required of the application to renew a resource.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
optional func resourceLoader(_ resourceLoader: AVAssetResourceLoader, shouldWaitForRenewalOfRequestedResource renewalRequest: AVAssetResourceRenewalRequest) -> Bool
```

## Parameters

- `resourceLoader`: The resource loader.
- `renewalRequest`: An instance of `AVAssetResourceRenewalRequest` that provides information about the requested resource.

## Return Value

[`true`](../../swift/true.md) if the delegate can renew the resource; otherwise [`false`](../../swift/false.md).

## Discussion

Delegates receive this message when assistance is required to renew a resource previously loaded by [`resourceLoader(_:shouldWaitForLoadingOfRequestedResource:)`](resourceloader(__shouldwaitforloadingofrequestedresource_)~bd7cc9.md). For example, this method is invoked to for decryption keys that require renewal, as indicated in a response to a prior invocation of [`resourceLoader(_:shouldWaitForLoadingOfRequestedResource:)`](resourceloader(__shouldwaitforloadingofrequestedresource_)~bd7cc9.md).

If the result is [`true`](../../swift/true.md), the resource loader expects invocation, either subsequently or immediately, of either the `AVAssetResourceRenewalRequest` method `finishLoading` or `finishLoadingWithError:`. If you intend to finish loading the resource after your handling of this message returns, you must retain the `renewalRequest` until after loading is finished.

If the result is [`false`](../../swift/false.md), the resource loader treats the loading of the resource as having failed.

> **Note**
>
>  If the delegate’s implementation of -[`resourceLoader(_:shouldWaitForLoadingOfRequestedResource:)`](resourceloader(__shouldwaitforloadingofrequestedresource_)~bd7cc9.md) returns [`true`](../../swift/true.md) without finishing the loading request immediately, it may be invoked again with another loading request before the prior request is finished; therefore in such cases the delegate should be prepared to manage multiple loading requests.

## See Also

### Processing resource requests

- [`resourceLoader(_:shouldWaitForLoadingOfRequestedResource:)`](resourceloader(__shouldwaitforloadingofrequestedresource_)~bd7cc9.md) — Asks the delegate if it wants to load the requested resource.
- [`resourceLoader(_:didCancel:)`](resourceloader(__didcancel_)-3nl51~fc5a35.md) — Informs the delegate that a prior loading request has been cancelled.
