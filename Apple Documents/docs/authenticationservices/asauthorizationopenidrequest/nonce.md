---
title: "nonce"
path: /documentation/authenticationservices/asauthorizationopenidrequest/nonce
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationopenidrequest/nonce
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# nonce

*Instance Property*

A string value to pass to the identity provider.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var nonce: String? { get set }
```

## Discussion

You can verify this value with the identity token provided as part of a successful ASAuthorization response.

The nonce size may depend on the actual technology used, and an error might be returned by the request execution.
