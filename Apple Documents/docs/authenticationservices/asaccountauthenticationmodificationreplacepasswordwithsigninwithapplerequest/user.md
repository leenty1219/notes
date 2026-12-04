---
title: "user"
path: /documentation/authenticationservices/asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest/user
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest/user
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# user

*Instance Property*

The user name of the account to upgrade.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
var user: String { get }
```

## See Also

### Creating Upgrade Requests in Your App

- [`init(user:serviceIdentifier:userInfo:)`](init(user_serviceidentifier_userinfo_)~62799d.md) — Creates a request to upgrade from using passwords to using Sign in with Apple.
- [`serviceIdentifier`](serviceidentifier.md) — An identifier that represents a particular service that the user needs a credential for, like a web site.
- [`userInfo`](userinfo.md) — A dictionary that contains values to pass to your account modification extension.
