---
title: "authorizedScopes"
path: /documentation/authenticationservices/asauthorizationappleidcredential/authorizedscopes
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidcredential/authorizedscopes
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# authorizedScopes

*Instance Property*

The contact information the user authorized your app to access.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var authorizedScopes: [ASAuthorization.Scope] { get }
```

## See Also

### Getting Contact Information

- [`fullName`](fullname.md) — The user’s full name from their Apple ID or a user-submitted value provided from the Sign in with Apple UI.
- [`email`](email.md) — The user’s email address.
