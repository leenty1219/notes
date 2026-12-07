---
title: "credentialWithUser:password:"
path: /documentation/authenticationservices/aspasswordcredential/credentialwithuser:password:
url: https://developer.apple.com/documentation/authenticationservices/aspasswordcredential/credentialwithuser:password:
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+"
---

# credentialWithUser:password:

*Type Method*

Creates a password credential instance with a given user name and password.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+

```occ
+ (instancetype) credentialWithUser:(NSString *) user password:(NSString *) password;
```

## Parameters

- `user`: The username for the credential.
- `password`: The password for the credential.

## Return Value

The credential object.

## See Also

### Creating a credential

- [`init(user:password:)`](init(user_password_)~b18f5e.md) — Initializes a password credential.
