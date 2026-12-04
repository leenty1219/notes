---
title: "displayName"
path: /documentation/corespotlight/csperson/displayname
url: https://developer.apple.com/documentation/corespotlight/csperson/displayname
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# displayName

*Instance Property*

A display name for the person.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var displayName: String? { get }
```

## Discussion

Use this optional property to provide a name for the person object that can be displayed to users.

## See Also

### Accessing person properties

- [`contactIdentifier`](contactidentifier.md) — The identifier for the contact associated with the person.
- [`handleIdentifier`](handleidentifier.md) — A key that identifies the type of contact property represented by the person object’s handle.
- [`handles`](handles.md) — An array of contact handles related to the person.
