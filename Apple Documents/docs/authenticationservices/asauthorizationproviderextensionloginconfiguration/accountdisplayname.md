---
title: "accountDisplayName"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/accountdisplayname
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/accountdisplayname
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# accountDisplayName

*Instance Property*

The display name for the account.

**Availability:** macOS 13.0+

```swift
var accountDisplayName: String? { get set }
```

## Mentioned in

- [Configuring authentication with the identity provider (IdP)](../configuring-authentication-with-the-identity-provider-idp.md)

## Discussion

The system uses this value for notifications and login prompts.

## See Also

### Obtaining the recommended configuration

- [`invalidCredentialPredicate`](invalidcredentialpredicate.md) — The predicate string that identifies invalid credential errors.
