---
title: "ownership"
path: /documentation/appintents/ownershipprovidingentity/ownership
url: https://developer.apple.com/documentation/appintents/ownershipprovidingentity/ownership
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# ownership

*Instance Property*

The sharing and ownership state of the entity.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var ownership: EntityOwnership { get }
```

## Discussion

Return a value that identifies the entity’s owner, its collaborators, and whether the entity is publicly accessible.
