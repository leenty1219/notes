---
title: "isAuthorizationRequiredForPlayback"
path: /documentation/avfoundation/avplayeritem/isauthorizationrequiredforplayback
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/isauthorizationrequiredforplayback
kind: property
module: AVFoundation
platforms: "Mac Catalyst 13.0+, macOS 10.7+"
---

# isAuthorizationRequiredForPlayback

*Instance Property*

A Boolean value that indicates whether authorization is required to play the content.

**Availability:** Mac Catalyst 13.0+, macOS 10.7+

```swift
var isAuthorizationRequiredForPlayback: Bool { get }
```

## Discussion

This property reports whether authorization is required for the item’s content to be played. If it does not require authorization, then none of the other authorization-related  methods or properties apply (though they will return sensible values where possible).

This property is not key-value observable.

## See Also

### Managing playback authorization in macOS

- [`isContentAuthorizedForPlayback`](iscontentauthorizedforplayback.md) — A Boolean value that indicates whether the content has been authorized by the user.
- [`isApplicationAuthorizedForPlayback`](isapplicationauthorizedforplayback.md) — A Boolean value that indicates whether the application can be used to play the content.
- [`requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)`](requestcontentauthorizationasynchronously(withtimeoutinterval_completionhandler_)~98f15b.md) — Presents the user the opportunity to authorize the content for playback.
- [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) — The status of the most recent content authorization request.
- [`AVContentAuthorizationStatus`](../avcontentauthorizationstatus.md) — A value representing the status of a content authorization request.
- [`cancelContentAuthorizationRequest()`](cancelcontentauthorizationrequest().md) — Cancels the currently outstanding content authorization request.
