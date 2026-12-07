---
title: "userInfo"
path: /documentation/authenticationservices/asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/userinfo
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/userinfo
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# userInfo

*Instance Property*

A dictionary that contains values to pass to your account modification extension.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
var userInfo: [AnyHashable : Any]? { get }
```

## See Also

### Creating Upgrade Requests in Your App

- [`init(user:serviceIdentifier:userInfo:)`](init(user_serviceidentifier_userinfo_)~62799d.md) — Creates a request to upgrade from using a weak password to using a strong system-generated password.
- [`user`](user.md) — The user name of the account to upgrade.
- [`serviceIdentifier`](serviceidentifier.md) — An identifier that represents a particular service that the user needs a credential for, like a web site.
