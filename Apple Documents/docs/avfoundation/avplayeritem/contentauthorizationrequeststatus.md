---
title: "contentAuthorizationRequestStatus"
path: /documentation/avfoundation/avplayeritem/contentauthorizationrequeststatus
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/contentauthorizationrequeststatus
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# contentAuthorizationRequestStatus

*Instance Property*

The status of the most recent content authorization request.

**Availability:** macOS 10.7+

```swift
var contentAuthorizationRequestStatus: AVContentAuthorizationStatus { get }
```

## Discussion

This property reports the authorization status as determined by the most recent call to [`requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)`](requestcontentauthorizationasynchronously(withtimeoutinterval_completionhandler_)~98f15b.md).

The value will be [`AVContentAuthorizationStatus.unknown`](../avcontentauthorizationstatus/unknown.md) before the first call and between the time a request call is made and just prior to the completion handler being executed (thus it is safe to query this property from the completion handler).

This value is not key-value observable.

## See Also

### Managing playback authorization in macOS

- [`isContentAuthorizedForPlayback`](iscontentauthorizedforplayback.md) — A Boolean value that indicates whether the content has been authorized by the user.
- [`isAuthorizationRequiredForPlayback`](isauthorizationrequiredforplayback.md) — A Boolean value that indicates whether authorization is required to play the content.
- [`isApplicationAuthorizedForPlayback`](isapplicationauthorizedforplayback.md) — A Boolean value that indicates whether the application can be used to play the content.
- [`requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)`](requestcontentauthorizationasynchronously(withtimeoutinterval_completionhandler_)~98f15b.md) — Presents the user the opportunity to authorize the content for playback.
- [`AVContentAuthorizationStatus`](../avcontentauthorizationstatus.md) — A value representing the status of a content authorization request.
- [`cancelContentAuthorizationRequest()`](cancelcontentauthorizationrequest().md) — Cancels the currently outstanding content authorization request.
