---
title: "ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput.OperationResult.read(data:)"
path: /documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobassertionoutput-swift.struct/operationresult/read(data:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentiallargeblobassertionoutput-swift.struct/operationresult/read(data:)
kind: case
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput.OperationResult.read(data:)

*Case*

A result that represents data the system reads from the blob.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
case read(data: Data?)
```

## Parameters

- `data`: The data the system reads from the blob, if the read succeeds.

## See Also

### Results

- [`ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput.OperationResult.write(success:)`](write(success_)~d9232b.md) — A result that represents data the system writes to the blob.
