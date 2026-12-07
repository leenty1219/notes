---
title: "customScheme(_:)"
path: /documentation/authenticationservices/aswebauthenticationsession/callback/customscheme(_:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/callback/customscheme(_:)
kind: method
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# customScheme(_:)

*Type Method*

Creates a callback object that matches against URLs with the given custom scheme.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```swift
class func customScheme(_ customScheme: String) -> Self
```

## Parameters

- `customScheme`: The custom scheme that the app requires in the callback URL.

## Discussion

The following example creates a session that requires a callback with a custom URL scheme:

```swift
let session = ASWebAuthenticationSession(
    url: URL(string: "https://example.com/oauth/login/authorize")!,
    callback: .customScheme("myappscheme")
) { callbackURL, error in
    // Handle the session result.
}
```

## See Also

### Creating callbacks

- [`https(host:path:)`](https(host_path_)~14cd1c.md) — Creates a callback object that matches against HTTPS URLs with the given host and path.
