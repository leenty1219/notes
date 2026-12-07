---
title: "requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)"
path: /documentation/avfoundation/avplayeritem/requestcontentauthorizationasynchronously(withtimeoutinterval:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/requestcontentauthorizationasynchronously(withtimeoutinterval:completionhandler:)
kind: method
module: AVFoundation
platforms: "macOS 10.7+"
---

# requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)

*Instance Method*

Presents the user the opportunity to authorize the content for playback.

**Availability:** macOS 10.7+

```swift
func requestContentAuthorizationAsynchronously(withTimeoutInterval timeoutInterval: TimeInterval, completionHandler handler: @escaping @Sendable () -> Void)
```
*Platforms: macOS*

```swift
func requestContentAuthorization(withTimeoutInterval timeoutInterval: TimeInterval) async
```
*Platforms: macOS*

## Parameters

- `timeoutInterval`: The maximum amount of time in seconds to wait for the user to authorize the content before calling the handler block with a timeout result.
- `handler`: The block to be called upon completion.

## Discussion

Calling this method will present the user with the opportunity to authorize the content (for example, by launching iTunes and prompting the user to enter their Apple ID and password).

When the user has taken action (or the timeout has elapsed), the completion handler is invoked. You determine the status of the authorization attempt by checking the value of the [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) property.

Even if the status indicates a completed authorization, the content may still not be authorized (for example, if the user authorizes an Apple ID other than that associated with the content).  You should re-check the value of [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) to verify whether the content has actually been authorized before continuing.  It is not necessary to call this method if the value of [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) is already true.

## See Also

### Managing playback authorization in macOS

- [`isContentAuthorizedForPlayback`](iscontentauthorizedforplayback.md) — A Boolean value that indicates whether the content has been authorized by the user.
- [`isAuthorizationRequiredForPlayback`](isauthorizationrequiredforplayback.md) — A Boolean value that indicates whether authorization is required to play the content.
- [`isApplicationAuthorizedForPlayback`](isapplicationauthorizedforplayback.md) — A Boolean value that indicates whether the application can be used to play the content.
- [`contentAuthorizationRequestStatus`](contentauthorizationrequeststatus.md) — The status of the most recent content authorization request.
- [`AVContentAuthorizationStatus`](../avcontentauthorizationstatus.md) — A value representing the status of a content authorization request.
- [`cancelContentAuthorizationRequest()`](cancelcontentauthorizationrequest().md) — Cancels the currently outstanding content authorization request.
