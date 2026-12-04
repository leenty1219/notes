---
title: "attestKey:clientDataHash:completion:"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/attestkey:clientdatahash:completion:
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/attestkey:clientdatahash:completion:
kind: method
module: Authentication Services
platforms: "macOS 15.4+"
---

# attestKey:clientDataHash:completion:

*Instance Method*

**Availability:** macOS 15.4+

```occ
- (void) attestKey:(ASAuthorizationProviderExtensionKeyType) keyType clientDataHash:(NSData *) clientDataHash completion:(void (^)(NSArray *attestationCertificates, NSError *error)) completion;
```

## Parameters

- `keyType`: The key type for the attestation.
- `clientDataHash`: A SHA256 hash of a unique, single-use data block that embeds a challenge from your server.
- `completion`: A closure that the method calls upon completion with the following parameters:

  - attestationCertificates An array of certificates that verify the validity of the key associated with the keyType. Send this to your server for processing.
- error A DCError instance that indicates the reason for failure, or nil on success.

## Discussion

Provides a new or cached attestation for the specified key type.
