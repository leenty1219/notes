---
title: "serviceIdentifier"
path: /documentation/authenticationservices/asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest/serviceidentifier
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest/serviceidentifier
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# serviceIdentifier

*Instance Property*

An identifier that represents a particular service that the user needs a credential for, like a web site.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
var serviceIdentifier: ASCredentialServiceIdentifier { get }
```

## See Also

### Creating Upgrade Requests in Your App

- [`init(user:serviceIdentifier:userInfo:)`](init(user_serviceidentifier_userinfo_)~62799d.md) — Creates a request to upgrade from using passwords to using Sign in with Apple.
- [`user`](user.md) — The user name of the account to upgrade.
- [`userInfo`](userinfo.md) — A dictionary that contains values to pass to your account modification extension.
