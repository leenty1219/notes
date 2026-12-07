---
title: "AVContentAuthorizationStatus"
path: /documentation/avfoundation/avcontentauthorizationstatus
url: https://developer.apple.com/documentation/avfoundation/avcontentauthorizationstatus
kind: enum
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVContentAuthorizationStatus

*Enumeration*

A value representing the status of a content authorization request.

**Availability:** macOS 10.7+

```swift
enum AVContentAuthorizationStatus
```

## Overview

Even if authorization is completed by the user, there is no guarantee that the content will then be authorized. You should re-check whether the content is authorized before proceeding.

## Topics

### Content authorization statuses

- [`AVContentAuthorizationStatus.unknown`](avcontentauthorizationstatus/unknown.md) — The content authorization content request hasn’t completed.
- [`AVContentAuthorizationStatus.completed`](avcontentauthorizationstatus/completed.md) — The last completed call to request content authorization completed.
- [`AVContentAuthorizationStatus.cancelled`](avcontentauthorizationstatus/cancelled.md) — The last call to request content authorization was cancelled by the user.
- [`AVContentAuthorizationStatus.timedOut`](avcontentauthorizationstatus/timedout.md) — The last call to request content authorization was cancelled because the timeout interval was reached.
- [`AVContentAuthorizationStatus.busy`](avcontentauthorizationstatus/busy.md) — The last call to request content authorization couldn’t be completed because another asset is currently attempting authorization.
- [`AVContentAuthorizationStatus.notAvailable`](avcontentauthorizationstatus/notavailable.md) — The last call to request content authorization couldn’t be completed because there was no known mechanism by which to attempt authorization.
- [`AVContentAuthorizationStatus.notPossible`](avcontentauthorizationstatus/notpossible.md) — The last call to request content authorization couldn’t be completed in a non-recoverable way.

### Initializers

- [`init(rawValue:)`](avcontentauthorizationstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing playback authorization in macOS

- [`isContentAuthorizedForPlayback`](avplayeritem/iscontentauthorizedforplayback.md) — A Boolean value that indicates whether the content has been authorized by the user.
- [`isAuthorizationRequiredForPlayback`](avplayeritem/isauthorizationrequiredforplayback.md) — A Boolean value that indicates whether authorization is required to play the content.
- [`isApplicationAuthorizedForPlayback`](avplayeritem/isapplicationauthorizedforplayback.md) — A Boolean value that indicates whether the application can be used to play the content.
- [`requestContentAuthorizationAsynchronously(withTimeoutInterval:completionHandler:)`](avplayeritem/requestcontentauthorizationasynchronously(withtimeoutinterval_completionhandler_)~98f15b.md) — Presents the user the opportunity to authorize the content for playback.
- [`contentAuthorizationRequestStatus`](avplayeritem/contentauthorizationrequeststatus.md) — The status of the most recent content authorization request.
- [`cancelContentAuthorizationRequest()`](avplayeritem/cancelcontentauthorizationrequest().md) — Cancels the currently outstanding content authorization request.
