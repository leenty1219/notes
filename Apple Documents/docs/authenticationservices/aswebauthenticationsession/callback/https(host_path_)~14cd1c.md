---
title: "https(host:path:)"
path: /documentation/authenticationservices/aswebauthenticationsession/callback/https(host:path:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/callback/https(host:path:)
kind: method
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# https(host:path:)

*Type Method*

Creates a callback object that matches against HTTPS URLs with the given host and path.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```swift
class func https(host: String, path: String) -> Self
```

## Parameters

- `host`: The host that the app requires in the callback URL. The host must be a member of a domain associated with the app, as described in [Supporting associated domains](../../../xcode/supporting-associated-domains.md).
- `path`: The path that the app requires in the callback URL.

## Discussion

The following example creates a session that requires a callback with an `https://` URL:

```swift
let session = ASWebAuthenticationSession(
    url: URL(string: "https://example.com/oauth/login/authorize")!,
    callback: .https(host: "auth.example.com", path: "/auth/callback/example")
) { callbackURL, error in
    // Handle the session result.
}
```

## See Also

### Creating callbacks

- [`customScheme(_:)`](customscheme(__)~417216.md) — Creates a callback object that matches against URLs with the given custom scheme.
