---
title: "init()"
path: /documentation/authenticationservices/ascredentialimportmanager/init()
url: https://developer.apple.com/documentation/authenticationservices/ascredentialimportmanager/init()
kind: init
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init()

*Initializer*

Creates an import manager instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
init()
```

## Discussion

Create an instance of this class when the system launches your app with an [`NSUserActivity`](../../foundation/nsuseractivity.md) of type `ASCredentialExchangeActivityType`, then call [`importCredentials(token:)`](importcredentials(token_)~edeb27.md) to import credentials from the source app.
