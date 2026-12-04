---
title: "isContentAuthorizedForPlayback"
path: /documentation/avfoundation/avplayeritem/iscontentauthorizedforplayback
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/iscontentauthorizedforplayback
kind: property
module: AVFoundation
platforms: "Mac Catalyst 13.0+, macOS 10.7+"
---

# isContentAuthorizedForPlayback

*Instance Property*

A Boolean value that indicates whether the content has been authorized by the user.

**Availability:** Mac Catalyst 13.0+, macOS 10.7+

```swift
var isContentAuthorizedForPlayback: Bool { get }
```

## Discussion

This property reports whether the user has provided the necessary credentials to the system in order for the content to be decrypted for playback.

Content authorization is independent of application authorization (see [`isApplicationAuthorizedForPlayback`](isapplicationauthorizedforplayback.md)) and that both must be granted in order for an application to be allowed to play protected content.

This property is not key-value observable.

## See Also

### Managing playback authorization in macOS

- [`isAuthorizationRequiredForPlayback`](isauthorizationrequiredforplayback.md) — A Boolean value that indicates whether authorization is required to play the content.
- [`isApplicationAuthorizedForPlayback`](isapplicationauthorizedforplayback.md) — A Boolean value that indicates whether the application can be used to play the content.
- [`requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)`](requestcontentauthorizationasynchronously(withtimeoutinterval_completionhandler_)~98f15b.md) — Presents the user the opportunity to authorize the content for playback.
- [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) — The status of the most recent content authorization request.
- [`AVContentAuthorizationStatus`](../avcontentauthorizationstatus.md) — A value representing the status of a content authorization request.
- [`cancelContentAuthorizationRequest()`](cancelcontentauthorizationrequest().md) — Cancels the currently outstanding content authorization request.
