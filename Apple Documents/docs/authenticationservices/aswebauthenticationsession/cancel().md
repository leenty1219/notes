---
title: "cancel()"
path: /documentation/authenticationservices/aswebauthenticationsession/cancel()
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/cancel()
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.2+"
---

# cancel()

*Instance Method*

Cancels a web authentication session.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.2+

```swift
func cancel()
```

## Mentioned in

- [Authenticating a User Through a Web Service](../authenticating-a-user-through-a-web-service.md)

## Discussion

If the session has already presented a view with the authentication webpage, calling this method dismisses that view. Calling [`cancel()`](cancel().md) on an already canceled session has no effect.

## See Also

### Starting and Stopping a Session

- [`canStart`](canstart.md) — A Boolean indicating whether the session can begin.
- [`start()`](start().md) — Starts a web authentication session.
