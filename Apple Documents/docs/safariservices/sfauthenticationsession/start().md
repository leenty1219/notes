---
title: "start()"
path: /documentation/safariservices/sfauthenticationsession/start()
url: https://developer.apple.com/documentation/safariservices/sfauthenticationsession/start()
kind: method
module: Safari Services
platforms: "iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# start()

*Instance Method*

Starts the session after initializing an instance of SFAuthenticationSession. This will trigger the consent dialog.

**Availability:** iOS 11.0+ (deprecated 12.0), iPadOS 11.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
func start() -> Bool
```

## See Also

### Instance Methods

- [`cancel()`](cancel().md) — Cancels the currently running session when the consent dialog is up or when the webpage is up. This is how applications stop the login process. *(deprecated)*
