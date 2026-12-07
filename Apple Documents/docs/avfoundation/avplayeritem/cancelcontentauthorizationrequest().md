---
title: "cancelContentAuthorizationRequest()"
path: /documentation/avfoundation/avplayeritem/cancelcontentauthorizationrequest()
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/cancelcontentauthorizationrequest()
kind: method
module: AVFoundation
platforms: "macOS 10.7+"
---

# cancelContentAuthorizationRequest()

*Instance Method*

Cancels the currently outstanding content authorization request.

**Availability:** macOS 10.7+

```swift
func cancelContentAuthorizationRequest()
```

## Discussion

Calling this method while a content authorization request is pending will cause that request to be cancelled and its completion handler to be invoked with a status of [`AVContentAuthorizationStatus.cancelled`](../avcontentauthorizationstatus/cancelled.md).

This method does not block.

## See Also

### Managing playback authorization in macOS

- [`isContentAuthorizedForPlayback`](iscontentauthorizedforplayback.md) — A Boolean value that indicates whether the content has been authorized by the user.
- [`isAuthorizationRequiredForPlayback`](isauthorizationrequiredforplayback.md) — A Boolean value that indicates whether authorization is required to play the content.
- [`isApplicationAuthorizedForPlayback`](isapplicationauthorizedforplayback.md) — A Boolean value that indicates whether the application can be used to play the content.
- [`requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)`](requestcontentauthorizationasynchronously(withtimeoutinterval_completionhandler_)~98f15b.md) — Presents the user the opportunity to authorize the content for playback.
- [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) — The status of the most recent content authorization request.
- [`AVContentAuthorizationStatus`](../avcontentauthorizationstatus.md) — A value representing the status of a content authorization request.
