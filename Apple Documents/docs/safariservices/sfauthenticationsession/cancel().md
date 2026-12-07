---
title: "cancel()"
path: /documentation/safariservices/sfauthenticationsession/cancel()
url: https://developer.apple.com/documentation/safariservices/sfauthenticationsession/cancel()
kind: method
module: Safari Services
platforms: "iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# cancel()

*Instance Method*

Cancels the currently running session when the consent dialog is up or when the webpage is up. This is how applications stop the login process.

**Availability:** iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
func cancel()
```

## See Also

### Instance Methods

- [`start()`](start().md) — Starts the session after initializing an instance of SFAuthenticationSession. This will trigger the consent dialog. *(deprecated)*
