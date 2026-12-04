---
title: "acceptedContactIdentifiers"
path: /documentation/authenticationservices/asauthorizationaccountcreationplatformpublickeycredentialrequest/acceptedcontactidentifiers
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationaccountcreationplatformpublickeycredentialrequest/acceptedcontactidentifiers
kind: property
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# acceptedContactIdentifiers

*Instance Property*

An ordered list of contact identifiers that the user can choose from during account creation. The order of this list indicates preference. Exactly one contact identifier from this list will be included in the response.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
final let acceptedContactIdentifiers: [ASContactIdentifierRequest]
```
