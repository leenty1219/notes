---
title: "instanceIdentifier"
path: /documentation/appintents/attributedentityidentifier/instanceidentifier
url: https://developer.apple.com/documentation/appintents/attributedentityidentifier/instanceidentifier
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# instanceIdentifier

*Instance Property*

The string that uniquely identifies this specific entity instance.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
let instanceIdentifier: String
```

## Discussion

This identifier distinguishes between different instances of the same entity type. It must be unique within the scope of its entity type.
