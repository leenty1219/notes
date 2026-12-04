---
title: "URLAuthenticationChallengeSender"
path: /documentation/foundation/urlauthenticationchallengesender
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallengesender
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLAuthenticationChallengeSender

*Protocol*

The `URLAuthenticationChallengeSender` protocol represents the interface that the sender of an authentication challenge must implement.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol URLAuthenticationChallengeSender : NSObjectProtocol, Sendable
```

## Overview

The methods in the protocol are generally sent by a delegate in response to receiving a [`connection(_:didReceive:)`](nsurlconnectiondelegate/connection(__didreceive_)~2ac528.md): or [`download(_:didReceive:)`](nsurldownloaddelegate/download(__didreceive_)-1pc0v~862600.md):. The different methods provide different ways of responding to authentication challenges.

> **Important**
>
>  This protocol is *only* for use with the legacy [`NSURLConnection`](nsurlconnection.md) and [`NSURLDownload`](nsurldownload.md) classes. It should not be used with [`URLSession`](urlsession.md)-based code, for which you respond to authentication challenges by passing [`URLSession.AuthChallengeDisposition`](urlsession/authchallengedisposition.md) constants to the provided completion handler blocks.

## Topics

### Protocol Methods

- [`cancel(_:)`](urlauthenticationchallengesender/cancel(__)~b0fffa.md) — Cancels a given authentication challenge.
- [`continueWithoutCredential(for:)`](urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) — Attempt to continue downloading a request without providing a credential for a given challenge.
- [`use(_:for:)`](urlauthenticationchallengesender/use(__for_)~5fc25a.md) — Attempt to use a given credential for a given authentication challenge.
- [`performDefaultHandling(for:)`](urlauthenticationchallengesender/performdefaulthandling(for_)~4a9f12.md) — Causes the system-provided default behavior to be used.
- [`rejectProtectionSpaceAndContinue(with:)`](urlauthenticationchallengesender/rejectprotectionspaceandcontinue(with_)~d9f1bf.md) — Rejects the currently supplied protection space.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
