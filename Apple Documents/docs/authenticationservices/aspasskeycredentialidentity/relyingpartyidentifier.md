---
title: "relyingPartyIdentifier"
path: /documentation/authenticationservices/aspasskeycredentialidentity/relyingpartyidentifier
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialidentity/relyingpartyidentifier
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# relyingPartyIdentifier

*Instance Property*

A string that identifies this identity’s relying party.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var relyingPartyIdentifier: String { get }
```

## Discussion

A passkey credential identity reports its `relyingPartyIdentifier` value as its [`serviceIdentifier`](../ascredentialidentity/serviceidentifier.md).
