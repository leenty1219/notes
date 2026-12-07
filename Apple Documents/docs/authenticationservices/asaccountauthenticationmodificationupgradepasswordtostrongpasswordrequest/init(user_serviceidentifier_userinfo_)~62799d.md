---
title: "init(user:serviceIdentifier:userInfo:)"
path: /documentation/authenticationservices/asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/init(user:serviceidentifier:userinfo:)
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/init(user:serviceidentifier:userinfo:)
kind: init
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# init(user:serviceIdentifier:userInfo:)

*Initializer*

Creates a request to upgrade from using a weak password to using a strong system-generated password.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
init(user: String, serviceIdentifier: ASCredentialServiceIdentifier, userInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `user`: The user name of the account to upgrade.
- `serviceIdentifier`: An identifier that represents a particular service that the user needs a credential for, like a web site.
- `userInfo`: A dictionary that contains values to pass to your account modification extension.

## Return Value

An initialized request object with details about the account to upgrade from using a weak password to a strong system-generated password.

## Discussion

If your extension needs information to authenticate with your server, such as an authentication token, set it in the `userInfo` dictionary before calling this method.

## See Also

### Creating Upgrade Requests in Your App

- [`user`](user.md) — The user name of the account to upgrade.
- [`serviceIdentifier`](serviceidentifier.md) — An identifier that represents a particular service that the user needs a credential for, like a web site.
- [`userInfo`](userinfo.md) — A dictionary that contains values to pass to your account modification extension.
