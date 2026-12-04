---
title: "init(url:callbackURLScheme:completionHandler:)"
path: /documentation/authenticationservices/aswebauthenticationsession/init(url:callbackurlscheme:completionhandler:)-7fpox
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/init(url:callbackurlscheme:completionhandler:)-7fpox
kind: init
module: Authentication Services
platforms: "iOS 12.0+ (deprecated 27.2), iPadOS 12.0+ (deprecated 27.2), Mac Catalyst 12.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 16.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.2+ (deprecated 27.2)"
---

# init(url:callbackURLScheme:completionHandler:)

*Initializer*

Creates a web authentication session instance.

**Availability:** iOS 12.0+ (deprecated 27.2), iPadOS 12.0+ (deprecated 27.2), Mac Catalyst 12.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 16.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.2+ (deprecated 27.2)

```swift
init(url URL: URL, callbackURLScheme: String?, completionHandler: @escaping ASWebAuthenticationSession.CompletionHandler)
```

## Parameters

- `URL`: A URL with the `http` or `https` scheme pointing to the authentication webpage.
- `callbackURLScheme`: The custom URL scheme that the app requires in the callback URL.
- `completionHandler`: A completion handler the session calls when it completes successfully, or when the user cancels the session.
