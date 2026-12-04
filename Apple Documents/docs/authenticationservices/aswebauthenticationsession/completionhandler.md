---
title: "ASWebAuthenticationSession.CompletionHandler"
path: /documentation/authenticationservices/aswebauthenticationsession/completionhandler
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/completionhandler
kind: typealias
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASWebAuthenticationSession.CompletionHandler

*Type Alias*

A completion handler for the web authentication session.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CompletionHandler = (URL?, (any Error)?) -> Void
```

## See Also

### Creating a session

- [`init(url:callback:completionHandler:)`](init(url_callback_completionhandler_)-6nut7~3c1c65.md) — Creates a web authentication session instance that uses a callback to evaluate a redirection URL.
- [`ASWebAuthenticationSession.Callback`](callback.md) — An object for evaluating navigation events in an authentication session.
