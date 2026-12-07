---
title: "serviceIdentifier"
path: /documentation/authenticationservices/ascredentialidentity/serviceidentifier
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentity/serviceidentifier
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# serviceIdentifier

*Instance Property*

An identifier that helps the system know with which apps or websites to associate this credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var serviceIdentifier: ASCredentialServiceIdentifier { get }
```

## See Also

### Distinguishing identities

- [`recordIdentifier`](recordidentifier.md) — A string used to correlate this identity to a record in your app’s own database.
