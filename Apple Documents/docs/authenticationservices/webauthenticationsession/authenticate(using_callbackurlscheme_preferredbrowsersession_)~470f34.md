---
title: "authenticate(using:callbackURLScheme:preferredBrowserSession:)"
path: /documentation/authenticationservices/webauthenticationsession/authenticate(using:callbackurlscheme:preferredbrowsersession:)
url: https://developer.apple.com/documentation/authenticationservices/webauthenticationsession/authenticate(using:callbackurlscheme:preferredbrowsersession:)
kind: method
module: AuthenticationServices
platforms: "iOS 16.4+ (deprecated 27.2), iPadOS 16.4+ (deprecated 27.2), Mac Catalyst 16.4+ (deprecated 27.2), macOS 13.3+ (deprecated 27.2), tvOS 16.4+ (deprecated 27.2), visionOS 1.0+, watchOS 9.4+ (deprecated 27.2)"
---

# authenticate(using:callbackURLScheme:preferredBrowserSession:)

*Instance Method*

Begins a web authentication session.

**Availability:** iOS 16.4+ (deprecated 27.2), iPadOS 16.4+ (deprecated 27.2), Mac Catalyst 16.4+ (deprecated 27.2), macOS 13.3+ (deprecated 27.2), tvOS 16.4+ (deprecated 27.2), visionOS 1.0+, watchOS 9.4+ (deprecated 27.2)

```swift
@MainActor func authenticate(using url: URL, callbackURLScheme: String, preferredBrowserSession: WebAuthenticationSession.BrowserSession? = nil) async throws -> URL
```

## Parameters

- `url`: A URL beginning with HTTP or HTTPS that points to the authentication webpage.
- `callbackURLScheme`: The app’s custom callback scheme.
- `preferredBrowserSession`: The preferred data-sharing behavior of the browser session. For more information, see [`WebAuthenticationSession.BrowserSession`](browsersession.md).

## Return Value

The URL that the authentication provider returns.
