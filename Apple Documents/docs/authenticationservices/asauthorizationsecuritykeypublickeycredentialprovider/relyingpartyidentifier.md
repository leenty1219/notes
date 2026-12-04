---
title: "relyingPartyIdentifier"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider/relyingpartyidentifier
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider/relyingpartyidentifier
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# relyingPartyIdentifier

*Instance Property*

The domain name of the service to authorize against.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var relyingPartyIdentifier: String { get }
```

## See Also

### Creating the request

- [`createCredentialAssertionRequest(challenge:)`](createcredentialassertionrequest(challenge_)~dd9232.md) — Creates an assertion request with a challenge.
- [`createCredentialRegistrationRequest(challenge:displayName:name:userID:)`](createcredentialregistrationrequest(challenge_displayname_name_userid_)~8f0184.md) — Creates a registration request with a challenge, display name, and user ID.
