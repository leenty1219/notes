---
title: "createCredentialRegistrationRequest(clientData:name:userID:requestStyle:)"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialregistrationrequest(clientdata:name:userid:requeststyle:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialregistrationrequest(clientdata:name:userid:requeststyle:)
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 16.6+, macOS 15.0+"
---

# createCredentialRegistrationRequest(clientData:name:userID:requestStyle:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 16.6+, macOS 15.0+

```swift
func createCredentialRegistrationRequest(clientData: ASPublicKeyCredentialClientData, name: String, userID: Data, requestStyle: ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest.RequestStyle) -> ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest
```

## See Also

### Creating requests

- [`createCredentialAssertionRequest(clientData:)`](createcredentialassertionrequest(clientdata_)~2b06e3.md) — Create a credential assertion request, for authenticating to the relying party.
- [`createCredentialRegistrationRequest(clientData:name:userID:)`](createcredentialregistrationrequest(clientdata_name_userid_)~7edd54.md) — Create a credential registration request, for registering a new passkey with the relying party.
