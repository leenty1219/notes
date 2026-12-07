---
title: "relyingPartyIdentifier"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/relyingpartyidentifier
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/relyingpartyidentifier
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# relyingPartyIdentifier

*Instance Property*

The domain name of the service to register or authorize against.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var relyingPartyIdentifier: String { get }
```

## See Also

### Creating the request

- [`createCredentialAssertionRequest(challenge:)`](createcredentialassertionrequest(challenge_)~dd9232.md) — Creates an assertion request with a challenge.
- [`createCredentialRegistrationRequest(challenge:name:userID:)`](createcredentialregistrationrequest(challenge_name_userid_)~06670e.md) — Creates a registration request with a challenge, name, and user ID.
- [`createCredentialRegistrationRequest(challenge:name:userID:requestStyle:)`](createcredentialregistrationrequest(challenge_name_userid_requeststyle_)~53873a.md)
