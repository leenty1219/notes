---
title: "ASCredentialServiceIdentifier.IdentifierType.app"
path: /documentation/authenticationservices/ascredentialserviceidentifier/identifiertype/app
url: https://developer.apple.com/documentation/authenticationservices/ascredentialserviceidentifier/identifiertype/app
kind: case
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+"
---

# ASCredentialServiceIdentifier.IdentifierType.app

*Case*

The service identifier represents an App ID. When a service identifier of this type is provided to your extension for saving a password, the ASCredentialServiceIdentifier object will have a non-nil `displayName` property that contains a user friendly name for the app.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+

```swift
case app
```
