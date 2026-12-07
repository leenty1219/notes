---
title: "WebAuthenticationSession.BrowserSession"
path: /documentation/authenticationservices/webauthenticationsession/browsersession
url: https://developer.apple.com/documentation/authenticationservices/webauthenticationsession/browsersession
kind: struct
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# WebAuthenticationSession.BrowserSession

*Structure*

Describes the preferred browser session behavior.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
struct BrowserSession
```

## Topics

### Behaviors

- [`ephemeral`](browsersession/ephemeral.md) — A session that doesn’t share cookies or other browsing data with a person’s normal browser session.
- [`shared`](browsersession/shared.md) — A session that can share cookies and other browsing data with a person’s normal browser session.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authenticating a session

- [`authenticate(using:callback:preferredBrowserSession:additionalHeaderFields:)`](authenticate(using_callback_preferredbrowsersession_additionalheaderfields_)~8e016b.md) — Begins a web authentication session.
- [`ASWebAuthenticationSession.Callback`](../aswebauthenticationsession/callback.md) — An object for evaluating navigation events in an authentication session.
