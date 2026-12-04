---
title: "isApplicationAuthorizedForPlayback"
path: /documentation/avfoundation/avplayeritem/isapplicationauthorizedforplayback
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/isapplicationauthorizedforplayback
kind: property
module: AVFoundation
platforms: "Mac Catalyst 13.0+, macOS 10.7+"
---

# isApplicationAuthorizedForPlayback

*Instance Property*

A Boolean value that indicates whether the application can be used to play the content.

**Availability:** Mac Catalyst 13.0+, macOS 10.7+

```swift
var isApplicationAuthorizedForPlayback: Bool { get }
```

## Discussion

This property reports whether or not the calling application is authorized to play the content associated with the item.

Application authorization is independent of content authorization (see [`isContentAuthorizedForPlayback`](iscontentauthorizedforplayback.md)) and that both must be granted in order for an application to be allowed to play protected content. Also, unlike content authorization, application authorization is not dependent on user credentials (that is, if `applicationAuthorizedForPlayback` is [`false`](../../swift/false.md), there are no means to obtain authorization).

This property is not key-value observable.

## See Also

### Managing playback authorization in macOS

- [`isContentAuthorizedForPlayback`](iscontentauthorizedforplayback.md) — A Boolean value that indicates whether the content has been authorized by the user.
- [`isAuthorizationRequiredForPlayback`](isauthorizationrequiredforplayback.md) — A Boolean value that indicates whether authorization is required to play the content.
- [`requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)`](requestcontentauthorizationasynchronously(withtimeoutinterval_completionhandler_)~98f15b.md) — Presents the user the opportunity to authorize the content for playback.
- [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) — The status of the most recent content authorization request.
- [`AVContentAuthorizationStatus`](../avcontentauthorizationstatus.md) — A value representing the status of a content authorization request.
- [`cancelContentAuthorizationRequest()`](cancelcontentauthorizationrequest().md) — Cancels the currently outstanding content authorization request.
