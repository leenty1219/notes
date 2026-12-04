---
title: "contactIdentifier"
path: /documentation/corespotlight/csperson/contactidentifier
url: https://developer.apple.com/documentation/corespotlight/csperson/contactidentifier
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# contactIdentifier

*Instance Property*

The identifier for the contact associated with the person.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var contactIdentifier: String? { get set }
```

## Discussion

When you use the contact’s [`identifier`](../../contacts/cncontact/identifier.md) value for the optional [`contactIdentifier`](contactidentifier.md) property, it enables a direct way to look up the associated contact.

## See Also

### Accessing person properties

- [`displayName`](displayname.md) — A display name for the person.
- [`handleIdentifier`](handleidentifier.md) — A key that identifies the type of contact property represented by the person object’s handle.
- [`handles`](handles.md) — An array of contact handles related to the person.
